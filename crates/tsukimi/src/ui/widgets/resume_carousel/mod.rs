mod slice_stage;

use std::{
    cell::{
        Cell,
        RefCell,
    },
    collections::HashMap,
    sync::LazyLock,
    time::Duration,
};

use adw::{
    prelude::*,
    subclass::prelude::*,
};
use gettextrs::gettext;
use gtk::{
    CompositeTemplate,
    gdk,
    gio,
    glib,
    template_callbacks,
};

pub use slice_stage::ResumeSliceStage;

use crate::{
    client::structs::SimpleListItem,
    ui::{
        provider::tu_item::{
            TuItem,
            item_type::EPISODE,
        },
        widgets::{
            fixed_bin::FixedBin,
            image_paintable::paintable_from_source,
            song_widget::format_duration,
            tu_item::{
                CardOptions,
                CardShape,
                TuItemAction,
                TuItemBasic,
                TuItemMenuPrelude,
                select_backdrop_picture_source,
                select_logo_picture_source,
                select_picture_source,
            },
        },
    },
    utils::spawn,
};

const MAX_HERO_SLIDES: usize = 6;
const MAX_LOGO_WIDTH: f32 = 380.0;
const MAX_LOGO_HEIGHT: f32 = 104.0;
const AUTO_ADVANCE_SECS: u64 = 8;

static HERO_IMAGE_SEMAPHORE: LazyLock<tokio::sync::Semaphore> =
    LazyLock::new(|| tokio::sync::Semaphore::new(4));

mod imp {
    use glib::subclass::InitializingObject;

    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/moe/tsuna/tsukimi/ui/resume_carousel.ui")]
    pub struct ResumeCarousel {
        #[template_child]
        pub revealer: TemplateChild<gtk::Revealer>,
        #[template_child]
        pub stage_overlay: TemplateChild<gtk::Overlay>,
        #[template_child]
        pub backdrop_picture: TemplateChild<gtk::Picture>,
        #[template_child]
        pub play_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub play_button_content: TemplateChild<adw::ButtonContent>,
        #[template_child]
        pub eyebrow_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub rating_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub rating_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub critic_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub critic_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub official_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub meta_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub hero_logo_frame: TemplateChild<FixedBin>,
        #[template_child]
        pub hero_logo: TemplateChild<gtk::Picture>,
        #[template_child]
        pub hero_title: TemplateChild<gtk::Label>,
        #[template_child]
        pub hero_subtitle: TemplateChild<gtk::Label>,
        #[template_child]
        pub hero_overview: TemplateChild<gtk::Label>,
        #[template_child]
        pub prev_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub next_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub dots_box: TemplateChild<gtk::Box>,

        pub items: RefCell<Vec<TuItem>>,
        pub active_index: Cell<usize>,
        pub hovering: Cell<bool>,
        pub backdrop_cache: RefCell<HashMap<String, gdk::Paintable>>,
        pub logo_cache: RefCell<HashMap<String, gdk::Paintable>>,
        pub image_cancellables: RefCell<Vec<gio::Cancellable>>,
        pub image_generation: Cell<u64>,
        pub backdrop_fade: RefCell<Option<adw::TimedAnimation>>,
        pub logo_fade: RefCell<Option<adw::TimedAnimation>>,
        pub auto_timer: RefCell<Option<glib::SourceId>>,
        pub dot_buttons: RefCell<Vec<gtk::Button>>,
        pub popover: RefCell<Option<gtk::PopoverMenu>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ResumeCarousel {
        const NAME: &'static str = "ResumeCarousel";
        type Type = super::ResumeCarousel;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            FixedBin::ensure_type();
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ResumeCarousel {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();

            let motion = gtk::EventControllerMotion::new();
            motion.connect_enter(glib::clone!(
                #[weak]
                obj,
                move |_, _, _| {
                    obj.imp().hovering.set(true);
                }
            ));
            motion.connect_leave(glib::clone!(
                #[weak]
                obj,
                move |_| {
                    obj.imp().hovering.set(false);
                }
            ));
            self.stage_overlay.add_controller(motion);

            obj.add_controller(obj.gesture_click());
        }

        fn dispose(&self) {
            super::ResumeCarousel::stop_animation(&self.backdrop_fade);
            super::ResumeCarousel::stop_animation(&self.logo_fade);
            if let Some(source_id) = self.auto_timer.borrow_mut().take() {
                source_id.remove();
            }
            if let Some(popover) = self.popover.borrow_mut().take() {
                popover.unparent();
            }
            for cancellable in self.image_cancellables.borrow_mut().drain(..) {
                cancellable.cancel();
            }
            self.backdrop_cache.borrow_mut().clear();
            self.logo_cache.borrow_mut().clear();
        }
    }

    impl WidgetImpl for ResumeCarousel {}
    impl BinImpl for ResumeCarousel {}
}

glib::wrapper! {
    pub struct ResumeCarousel(ObjectSubclass<imp::ResumeCarousel>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for ResumeCarousel {
    fn default() -> Self {
        Self::new()
    }
}

#[template_callbacks]
impl ResumeCarousel {
    pub fn new() -> Self {
        glib::Object::new()
    }

    pub fn set_hero_height(&self, height: i32) {
        let clamped = height.clamp(380, 920);
        let overlay = self.imp().stage_overlay.get();
        if (overlay.height_request() - clamped).abs() >= 4 {
            overlay.set_height_request(clamped);
        }
    }

    pub fn set_items(&self, items: Vec<SimpleListItem>) {
        let imp = self.imp();
        if items.is_empty() {
            for cancellable in imp.image_cancellables.borrow_mut().drain(..) {
                cancellable.cancel();
            }
            if let Some(timer) = imp.auto_timer.borrow_mut().take() {
                timer.remove();
            }
            imp.items.borrow_mut().clear();
            imp.backdrop_cache.borrow_mut().clear();
            imp.logo_cache.borrow_mut().clear();
            imp.revealer.set_reveal_child(false);
            self.set_visible(false);
            return;
        }

        let limited_raw: Vec<SimpleListItem> =
            items.into_iter().take(MAX_HERO_SLIDES).collect();
        let tu_items: Vec<TuItem> = limited_raw
            .iter()
            .cloned()
            .map(TuItem::from_simple)
            .collect();

        let prev_active_id = self.active_item_id();
        let next_idx = prev_active_id
            .as_deref()
            .and_then(|id| tu_items.iter().position(|it| it.id() == id))
            .unwrap_or(0);

        imp.active_index.set(next_idx);
        imp.items.replace(tu_items.clone());

        self.preload_slide_images(&limited_raw, &tu_items);
        self.rebuild_dots(tu_items.len());
        self.sync_active_slide(false);
        self.restart_auto_timer();

        self.set_visible(true);
        imp.revealer.set_reveal_child(true);
    }

    pub fn remove_item(&self, item_id: &str) {
        let imp = self.imp();
        imp.backdrop_cache.borrow_mut().remove(item_id);
        imp.logo_cache.borrow_mut().remove(item_id);
        let remaining = {
            let mut list = imp.items.borrow_mut();
            list.retain(|it| it.id() != item_id);
            list.len()
        };
        if remaining == 0 {
            if let Some(timer) = imp.auto_timer.borrow_mut().take() {
                timer.remove();
            }
            imp.revealer.set_reveal_child(false);
            self.set_visible(false);
            return;
        }
        if imp.active_index.get() >= remaining {
            imp.active_index.set(0);
        }
        self.rebuild_dots(remaining);
        self.sync_active_slide(true);
    }

    pub fn active_item_id(&self) -> Option<String> {
        self.active_item().map(|item| item.id())
    }

    fn active_item(&self) -> Option<TuItem> {
        let imp = self.imp();
        let list = imp.items.borrow();
        list.get(imp.active_index.get()).cloned()
    }

    pub fn hero_cover_widget(&self, _item_id: &str) -> Option<gtk::Widget> {
        None
    }

    pub fn reset_hover_for_hero(&self) {}

    fn restart_auto_timer(&self) {
        let imp = self.imp();
        if let Some(old) = imp.auto_timer.borrow_mut().take() {
            old.remove();
        }
        if imp.items.borrow().len() <= 1 {
            return;
        }
        let timer = glib::timeout_add_local(
            Duration::from_secs(AUTO_ADVANCE_SECS),
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    let imp = obj.imp();
                    if !imp.hovering.get() && obj.is_mapped() && imp.items.borrow().len() > 1 {
                        obj.step_slide(1);
                    }
                    glib::ControlFlow::Continue
                }
            ),
        );
        imp.auto_timer.replace(Some(timer));
    }

    fn rebuild_dots(&self, count: usize) {
        let imp = self.imp();
        while let Some(child) = imp.dots_box.last_child() {
            imp.dots_box.remove(&child);
        }
        let multi = count > 1;
        imp.prev_button.set_visible(multi);
        imp.next_button.set_visible(multi);
        imp.dots_box.set_visible(multi);

        let mut buttons = Vec::with_capacity(count);
        if multi {
            for idx in 0..count {
                let btn = gtk::Button::new();
                btn.add_css_class("rex-hero-dot");
                btn.connect_clicked(glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    move |_| {
                        if obj.imp().active_index.get() != idx {
                            obj.imp().active_index.set(idx);
                            obj.sync_active_slide(true);
                            obj.restart_auto_timer();
                        }
                    }
                ));
                imp.dots_box.append(&btn);
                buttons.push(btn);
            }
        }
        imp.dot_buttons.replace(buttons);
    }

    fn update_dot_styles(&self) {
        let imp = self.imp();
        let active = imp.active_index.get();
        for (idx, btn) in imp.dot_buttons.borrow().iter().enumerate() {
            if idx == active {
                btn.add_css_class("active");
            } else {
                btn.remove_css_class("active");
            }
        }
    }

    fn step_slide(&self, delta: isize) {
        let imp = self.imp();
        let len = imp.items.borrow().len();
        if len <= 1 {
            return;
        }
        let cur = imp.active_index.get() as isize;
        let next = (cur + delta).rem_euclid(len as isize) as usize;
        imp.active_index.set(next);
        self.sync_active_slide(true);
    }

    fn preload_slide_images(&self, raw_items: &[SimpleListItem], tu_items: &[TuItem]) {
        let imp = self.imp();
        let generation = imp.image_generation.get().wrapping_add(1);
        imp.image_generation.set(generation);

        for cancellable in imp.image_cancellables.borrow_mut().drain(..) {
            cancellable.cancel();
        }

        let active_ids: Vec<String> = tu_items.iter().map(|it| it.id()).collect();
        imp.backdrop_cache
            .borrow_mut()
            .retain(|id, _| active_ids.contains(id));
        imp.logo_cache
            .borrow_mut()
            .retain(|id, _| active_ids.contains(id));

        let fallback_opts = CardOptions {
            shape: CardShape::Backdrop,
            prefer_thumb: true,
            prefer_parent_poster: false,
        };

        for (raw, item) in raw_items.iter().zip(tu_items.iter()) {
            let item_id = item.id();

            if !imp.backdrop_cache.borrow().contains_key(&item_id)
                && let Some(source) = select_backdrop_picture_source(item)
                    .or_else(|| select_picture_source(item, fallback_opts))
            {
                let cancellable = gio::Cancellable::new();
                imp.image_cancellables
                    .borrow_mut()
                    .push(cancellable.clone());
                let bg_id = item_id.clone();

                spawn(glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    async move {
                        let Ok(paintable) = paintable_from_source(
                            source,
                            None,
                            Some(cancellable),
                            &HERO_IMAGE_SEMAPHORE,
                        )
                        .await
                        else {
                            return;
                        };
                        let imp = obj.imp();
                        if imp.image_generation.get() != generation {
                            return;
                        }
                        imp.backdrop_cache
                            .borrow_mut()
                            .insert(bg_id.clone(), paintable);
                        if obj.active_item_id().as_deref() == Some(bg_id.as_str()) {
                            obj.sync_active_backdrop(&bg_id, true);
                        }
                    }
                ));
            }

            if !imp.logo_cache.borrow().contains_key(&item_id)
                && let Some(logo_source) = select_logo_picture_source(raw)
            {
                let cancellable = gio::Cancellable::new();
                imp.image_cancellables
                    .borrow_mut()
                    .push(cancellable.clone());
                let logo_id = item_id;

                spawn(glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    async move {
                        let Ok(paintable) = paintable_from_source(
                            logo_source,
                            None,
                            Some(cancellable),
                            &HERO_IMAGE_SEMAPHORE,
                        )
                        .await
                        else {
                            return;
                        };
                        let imp = obj.imp();
                        if imp.image_generation.get() != generation {
                            return;
                        }
                        imp.logo_cache
                            .borrow_mut()
                            .insert(logo_id.clone(), paintable);
                        if obj.active_item_id().as_deref() == Some(logo_id.as_str()) {
                            obj.sync_active_logo(&logo_id, true);
                        }
                    }
                ));
            }
        }
    }

    fn stop_animation(slot: &RefCell<Option<adw::TimedAnimation>>) {
        if let Some(prev) = slot.borrow_mut().take() {
            prev.skip();
        }
    }

    fn fade_in_widget(
        slot: &RefCell<Option<adw::TimedAnimation>>, widget: &gtk::Widget, duration_ms: u32,
    ) {
        Self::stop_animation(slot);
        widget.set_opacity(0.0);
        let target = adw::PropertyAnimationTarget::new(widget, "opacity");
        let anim = adw::TimedAnimation::new(widget, 0.0, 1.0, duration_ms, target);
        anim.set_easing(adw::Easing::EaseOutCubic);
        anim.play();
        slot.replace(Some(anim));
    }

    fn sync_active_backdrop(&self, item_id: &str, animate_in: bool) {
        let imp = self.imp();
        if let Some(paintable) = imp.backdrop_cache.borrow().get(item_id).cloned() {
            imp.backdrop_picture.set_paintable(Some(&paintable));
            if animate_in {
                Self::fade_in_widget(
                    &imp.backdrop_fade,
                    imp.backdrop_picture.upcast_ref::<gtk::Widget>(),
                    320,
                );
            } else {
                Self::stop_animation(&imp.backdrop_fade);
                imp.backdrop_picture.set_opacity(1.0);
            }
        } else {
            Self::stop_animation(&imp.backdrop_fade);
            imp.backdrop_picture.set_paintable(None::<&gdk::Paintable>);
        }
    }

    fn sync_active_logo(&self, item_id: &str, animate_in: bool) {
        let imp = self.imp();
        if let Some(paintable) = imp.logo_cache.borrow().get(item_id).cloned() {
            let was_visible = imp.hero_logo_frame.is_visible();
            let iw = paintable.intrinsic_width().max(1) as f32;
            let ih = paintable.intrinsic_height().max(1) as f32;
            let scale = (MAX_LOGO_WIDTH / iw).min(MAX_LOGO_HEIGHT / ih).min(1.0);
            let w = (iw * scale).round().max(1.0) as i32;
            let h = (ih * scale).round().max(1.0) as i32;
            imp.hero_logo_frame.set_fixed_size(w, h);
            imp.hero_logo.set_paintable(Some(&paintable));
            imp.hero_logo_frame.set_visible(true);
            imp.hero_title.set_visible(false);
            if animate_in && !was_visible {
                Self::fade_in_widget(
                    &imp.logo_fade,
                    imp.hero_logo.upcast_ref::<gtk::Widget>(),
                    260,
                );
            } else {
                Self::stop_animation(&imp.logo_fade);
                imp.hero_logo.set_opacity(1.0);
            }
        } else {
            Self::stop_animation(&imp.logo_fade);
            imp.hero_logo.set_paintable(None::<&gdk::Paintable>);
            imp.hero_logo_frame.set_visible(false);
            imp.hero_title.set_visible(true);
        }
    }

    fn sync_active_slide(&self, animate: bool) {
        let imp = self.imp();
        self.update_dot_styles();
        let Some(item) = self.active_item() else {
            return;
        };

        let item_id = item.id();
        self.sync_active_backdrop(&item_id, animate);

        let is_episode = item.item_type() == EPISODE;
        let pos_secs = item.playback_position_ticks() / 10_000_000;
        let run_secs = item.run_time_ticks() / 10_000_000;

        if is_episode {
            let series_title = item.series_name().unwrap_or_else(|| item.name());
            imp.hero_title.set_label(&series_title);

            let ep_prefix = match (item.parent_index_number(), item.index_number()) {
                (s, e) if s > 0 && e > 0 => format!("S{s}E{e} · "),
                (_, e) if e > 0 => format!("E{e} · "),
                _ => String::new(),
            };
            let episode_name = item.name();
            let sub = format!("{ep_prefix}{episode_name}");
            imp.hero_subtitle.set_label(&sub);
            imp.hero_subtitle.set_visible(!episode_name.trim().is_empty());
        } else {
            imp.hero_title.set_label(&item.name());
            let sub = item
                .tagline()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .unwrap_or_default();
            imp.hero_subtitle.set_label(&sub);
            imp.hero_subtitle.set_visible(!sub.is_empty());
        }

        self.sync_active_logo(&item_id, animate);

        let rating = item
            .rating()
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty() && r != "0.0");
        if let Some(rating) = rating {
            imp.rating_label.set_label(&rating);
            imp.rating_box.set_visible(true);
        } else {
            imp.rating_box.set_visible(false);
        }

        let critic = item
            .critic_rating()
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        if let Some(critic) = critic {
            imp.critic_label.set_label(&critic);
            imp.critic_box.set_visible(true);
        } else {
            imp.critic_box.set_visible(false);
        }

        let official = item
            .official_rating()
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
        if let Some(official) = official {
            imp.official_label.set_label(&official);
            imp.official_label.set_visible(true);
        } else {
            imp.official_label.set_visible(false);
        }

        let mut meta_parts: Vec<String> = Vec::new();
        if item.production_year() > 0 {
            meta_parts.push(item.production_year().to_string());
        }
        if pos_secs > 0 && run_secs > pos_secs {
            let rem = (run_secs - pos_secs) as i64;
            meta_parts.push(format!("{} {}", format_duration(rem), gettext("left")));
        } else if run_secs > 0 {
            meta_parts.push(format_duration(run_secs as i64));
        }
        let meta = meta_parts.join(" · ");
        imp.meta_label.set_label(&meta);
        imp.meta_label.set_visible(!meta.is_empty());
        imp.eyebrow_box.set_visible(
            imp.rating_box.is_visible()
                || imp.critic_box.is_visible()
                || imp.official_label.is_visible()
                || imp.meta_label.is_visible(),
        );

        let overview = item
            .overview()
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        imp.hero_overview.set_label(&overview);
        imp.hero_overview.set_visible(!overview.is_empty());

        let play_label = if pos_secs > 0 {
            format!("{} {}", gettext("Resume"), format_duration(pos_secs as i64))
        } else {
            gettext("Play")
        };
        imp.play_button_content.set_label(&play_label);
    }

    #[template_callback]
    fn on_prev_clicked(&self) {
        self.step_slide(-1);
        self.restart_auto_timer();
    }

    #[template_callback]
    fn on_next_clicked(&self) {
        self.step_slide(1);
        self.restart_auto_timer();
    }

    #[template_callback]
    fn on_details_clicked(&self) {
        if let Some(item) = self.active_item() {
            item.activate(self);
        }
    }

    #[template_callback]
    fn on_play_clicked(&self) {
        let Some(item) = self.active_item() else {
            return;
        };
        let is_playable = matches!(
            item.item_type().as_str(),
            "Movie" | "Episode" | "Video" | "MusicVideo"
        );
        if !is_playable {
            item.activate(self);
            return;
        }
        spawn(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            async move {
                item.play_video(&obj).await;
            }
        ));
    }
}

impl TuItemBasic for ResumeCarousel {
    fn item(&self) -> TuItem {
        self.active_item().unwrap_or_default()
    }
}

impl TuItemMenuPrelude for ResumeCarousel {
    fn popover(&self) -> &RefCell<Option<gtk::PopoverMenu>> {
        &self.imp().popover
    }
}
