pub mod feathered_thumb;
pub mod range_slider;
pub mod season_item;
pub mod wedge_card;
pub mod wedge_view;

use std::{
    cell::{
        Cell,
        RefCell,
    },
    sync::OnceLock,
};

use adw::{
    prelude::*,
    subclass::prelude::*,
};
use gettextrs::gettext;
use gtk::{
    CompositeTemplate,
    glib::{
        self,
        subclass::Signal,
    },
    template_callbacks,
};

pub use feathered_thumb::FeatheredThumb;
pub use range_slider::EpisodeRangeSlider;
pub use season_item::SeasonPopoverItem;
pub use wedge_card::EpisodeWedgeCard;
pub use wedge_view::EpisodeWedgeView;

use crate::{
    client::structs::SimpleListItem,
    ui::{
        provider::tu_item::TuItem,
        widgets::{
            fixed_bin::FixedBin,
            picture_loader::PictureLoader,
            song_widget::format_duration,
            tu_item::{
                CardOptions,
                CardShape,
                select_picture_source,
            },
        },
    },
};

const EP_THUMB_W: i32 = 272;
const EP_THUMB_H: i32 = 153;

mod imp {
    use glib::subclass::InitializingObject;

    use super::*;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/moe/tsuna/tsukimi/ui/episode_panel.ui")]
    pub struct EpisodePanel {
        #[template_child]
        pub(super) season_button: TemplateChild<gtk::MenuButton>,
        #[template_child]
        pub(super) season_popover: TemplateChild<gtk::Popover>,
        #[template_child]
        pub(super) season_list_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) count_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) search_entry: TemplateChild<gtk::SearchEntry>,
        #[template_child]
        pub(super) stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub(super) episodes_scrolled: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub(super) episodes_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) empty_reset_btn: TemplateChild<gtk::Button>,

        pub(super) season_names: RefCell<Vec<String>>,
        pub(super) season_items: RefCell<Vec<SeasonPopoverItem>>,
        pub(super) selected_season: Cell<usize>,
        pub(super) all_episodes: RefCell<Vec<SimpleListItem>>,
        pub(super) selected_episode_id: RefCell<Option<String>>,
        pub(super) episode_cards: RefCell<Vec<(String, gtk::Box)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for EpisodePanel {
        const NAME: &'static str = "EpisodePanel";
        type Type = super::EpisodePanel;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for EpisodePanel {
        fn constructed(&self) {
            self.parent_constructed();
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("season-changed")
                        .param_types([u32::static_type()])
                        .build(),
                    Signal::builder("season-view-more")
                        .param_types([u32::static_type()])
                        .build(),
                    Signal::builder("episode-activated")
                        .param_types([String::static_type()])
                        .build(),
                    Signal::builder("episode-play-requested")
                        .param_types([String::static_type()])
                        .build(),
                ]
            })
        }
    }

    impl WidgetImpl for EpisodePanel {}
    impl BinImpl for EpisodePanel {}
}

glib::wrapper! {
    pub struct EpisodePanel(ObjectSubclass<imp::EpisodePanel>)
        @extends gtk::Widget, adw::Bin,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for EpisodePanel {
    fn default() -> Self {
        Self::new()
    }
}

#[template_callbacks]
impl EpisodePanel {
    pub fn new() -> Self {
        glib::Object::new()
    }

    #[template_callback]
    fn on_search_changed(&self) {
        self.apply_filters();
    }

    #[template_callback]
    fn on_reset_filters_clicked(&self) {
        self.imp().search_entry.set_text("");
        self.apply_filters();
    }

    #[template_callback]
    fn on_scroll_left_clicked(&self) {
        let adj = self.imp().episodes_scrolled.hadjustment();
        let step = (adj.page_size() * 0.72).max(288.0);
        let target = (adj.value() - step).max(adj.lower());
        self.animate_scroll_to(target);
    }

    #[template_callback]
    fn on_scroll_right_clicked(&self) {
        let adj = self.imp().episodes_scrolled.hadjustment();
        let step = (adj.page_size() * 0.72).max(288.0);
        let max_val = (adj.upper() - adj.page_size()).max(adj.lower());
        let target = (adj.value() + step).min(max_val);
        self.animate_scroll_to(target);
    }

    fn animate_scroll_to(&self, target: f64) {
        let adj = self.imp().episodes_scrolled.hadjustment();
        let prop = adw::PropertyAnimationTarget::new(&adj, "value");
        let anim = adw::TimedAnimation::new(
            &self.imp().episodes_scrolled.get(),
            adj.value(),
            target,
            260,
            prop,
        );
        anim.set_easing(adw::Easing::EaseOutCubic);
        anim.play();
    }

    pub fn set_season_selector_visible(&self, visible: bool) {
        self.imp().season_button.set_visible(visible);
    }

    pub fn set_seasons(&self, seasons: &[SimpleListItem], selected_index: Option<u32>) {
        let imp = self.imp();
        let selected = selected_index.map(|i| i as usize).unwrap_or(0);
        imp.selected_season.set(selected);
        imp.season_names
            .replace(seasons.iter().map(|s| s.name.clone()).collect());

        while let Some(child) = imp.season_list_box.last_child() {
            imp.season_list_box.remove(&child);
        }

        let mut items = Vec::with_capacity(seasons.len());
        for (idx, season) in seasons.iter().enumerate() {
            let item = SeasonPopoverItem::for_season(idx as u32, season, idx == selected);
            item.connect_activated(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_, chosen| {
                    obj.imp().season_popover.popdown();
                    let changed = obj.imp().selected_season.get() != chosen as usize;
                    obj.update_selected_season_ui(chosen as usize);
                    if changed {
                        obj.emit_by_name::<()>("season-changed", &[&chosen]);
                    }
                }
            ));
            item.connect_view_more(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_, chosen| {
                    obj.imp().season_popover.popdown();
                    obj.emit_by_name::<()>("season-view-more", &[&chosen]);
                }
            ));
            imp.season_list_box.append(&item);
            items.push(item);
        }
        imp.season_items.replace(items);
        self.update_selected_season_ui(selected);
    }

    pub fn selected_season_index(&self) -> usize {
        self.imp().selected_season.get()
    }

    pub fn select_season_silently(&self, index: u32) {
        self.update_selected_season_ui(index as usize);
    }

    fn update_selected_season_ui(&self, index: usize) {
        let imp = self.imp();
        imp.selected_season.set(index);
        let label = imp
            .season_names
            .borrow()
            .get(index)
            .cloned()
            .unwrap_or_default();
        imp.season_button.set_label(&label);
        for (idx, item) in imp.season_items.borrow().iter().enumerate() {
            item.set_selected(idx == index);
        }
    }

    pub fn set_loading(&self) {
        self.imp().stack.set_visible_child_name("loading");
    }

    pub fn set_fallback(&self) {
        let imp = self.imp();
        imp.all_episodes.borrow_mut().clear();
        imp.episode_cards.borrow_mut().clear();
        imp.count_label.set_text("");
        imp.empty_reset_btn.set_visible(false);
        imp.stack.set_visible_child_name("fallback");
    }

    pub fn set_episodes(
        &self, episodes: Vec<SimpleListItem>, selected_id: Option<&str>, season_changed: bool,
    ) {
        let imp = self.imp();
        *imp.selected_episode_id.borrow_mut() = selected_id.map(ToOwned::to_owned);
        imp.count_label
            .set_text(&format!("{} {}", episodes.len(), gettext("Episodes")));
        imp.all_episodes.replace(episodes);

        if season_changed && !imp.search_entry.text().is_empty() {
            imp.search_entry.set_text("");
        }

        self.apply_filters();
    }

    pub fn set_selected_episode_id(&self, id: Option<&str>) {
        let imp = self.imp();
        *imp.selected_episode_id.borrow_mut() = id.map(ToOwned::to_owned);
        for (card_id, card) in imp.episode_cards.borrow().iter() {
            if Some(card_id.as_str()) == id {
                card.add_css_class("is-selected");
            } else {
                card.remove_css_class("is-selected");
            }
        }
    }

    fn apply_filters(&self) {
        let imp = self.imp();
        let all = imp.all_episodes.borrow();
        let query = imp.search_entry.text().trim().to_lowercase();

        let filtered: Vec<SimpleListItem> = all
            .iter()
            .filter(|ep| {
                if query.is_empty() {
                    return true;
                }
                let ep_code = match (ep.parent_index_number, ep.index_number) {
                    (Some(s), Some(e)) => format!("s{s}e{e} e{e} {e}"),
                    (None, Some(e)) => format!("e{e} {e}"),
                    _ => String::new(),
                };
                ep.name.to_lowercase().contains(&query)
                    || ep_code.contains(&query)
                    || ep
                        .overview
                        .as_deref()
                        .is_some_and(|o| o.to_lowercase().contains(&query))
            })
            .cloned()
            .collect();

        imp.empty_reset_btn
            .set_visible(!query.is_empty() && filtered.is_empty());

        while let Some(child) = imp.episodes_box.last_child() {
            imp.episodes_box.remove(&child);
        }
        imp.episode_cards.borrow_mut().clear();

        if filtered.is_empty() {
            imp.stack.set_visible_child_name("fallback");
            return;
        }

        let selected_id = imp.selected_episode_id.borrow().clone();
        let mut cards = Vec::with_capacity(filtered.len());
        for ep in &filtered {
            let is_selected = selected_id.as_deref() == Some(ep.id.as_str());
            let card = self.build_episode_card(ep, is_selected);
            imp.episodes_box.append(&card);
            cards.push((ep.id.clone(), card));
        }
        imp.episode_cards.replace(cards);
        imp.stack.set_visible_child_name("view");
    }

    fn build_episode_card(&self, ep: &SimpleListItem, is_selected: bool) -> gtk::Box {
        let card = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .width_request(EP_THUMB_W)
            .valign(gtk::Align::Start)
            .build();
        card.add_css_class("rex-episode-card");
        if is_selected {
            card.add_css_class("is-selected");
        }

        let thumb_frame = glib::Object::new::<FixedBin>();
        thumb_frame.set_fixed_size(EP_THUMB_W, EP_THUMB_H);

        let overlay = gtk::Overlay::new();
        overlay.set_overflow(gtk::Overflow::Hidden);
        overlay.add_css_class("rex-ep-thumb");

        let tu_item = TuItem::from_simple(ep.clone());
        let opts = CardOptions {
            shape: CardShape::Backdrop,
            prefer_thumb: true,
            ..Default::default()
        };
        if let Some(source) = select_picture_source(&tu_item, opts) {
            let loader = PictureLoader::new_for_source(source);
            overlay.set_child(Some(&loader));
        } else {
            let placeholder = gtk::Box::new(gtk::Orientation::Vertical, 0);
            placeholder.add_css_class("rex-ep-thumb-empty");
            overlay.set_child(Some(&placeholder));
        }

        // Episode index badge (bottom-left)
        let code_text = match (ep.parent_index_number, ep.index_number) {
            (Some(s), Some(e)) => format!("S{s}E{e}"),
            (None, Some(e)) => format!("E{e}"),
            _ => String::new(),
        };
        if !code_text.is_empty() {
            let badge = gtk::Label::new(Some(&code_text));
            badge.set_halign(gtk::Align::Start);
            badge.set_valign(gtk::Align::End);
            badge.set_margin_start(8);
            badge.set_margin_bottom(10);
            badge.add_css_class("rex-ep-badge");
            badge.add_css_class("numeric");
            overlay.add_overlay(&badge);
        }

        // Watched mark (top-right)
        if ep.user_data.as_ref().is_some_and(|ud| ud.played) {
            let check = gtk::Image::from_icon_name("object-select-symbolic");
            check.set_pixel_size(12);
            check.set_halign(gtk::Align::End);
            check.set_valign(gtk::Align::Start);
            check.set_margin_end(8);
            check.set_margin_top(8);
            check.add_css_class("rex-ep-watched");
            overlay.add_overlay(&check);
        }

        // Quick play button (bottom-right)
        let play_btn = gtk::Button::from_icon_name("media-playback-start-symbolic");
        play_btn.set_halign(gtk::Align::End);
        play_btn.set_valign(gtk::Align::End);
        play_btn.set_margin_end(8);
        play_btn.set_margin_bottom(10);
        play_btn.add_css_class("circular");
        play_btn.add_css_class("rex-ep-play-btn");
        let ep_id_play = ep.id.clone();
        play_btn.connect_clicked(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.set_selected_episode_id(Some(&ep_id_play));
                obj.emit_by_name::<()>("episode-play-requested", &[&ep_id_play]);
            }
        ));
        overlay.add_overlay(&play_btn);

        // Progress bar along bottom edge
        if let Some(pct) = ep
            .user_data
            .as_ref()
            .and_then(|ud| ud.played_percentage)
            .filter(|&p| p > 0.5 && p < 99.5)
        {
            let bar = gtk::ProgressBar::new();
            bar.set_fraction((pct / 100.0).clamp(0.0, 1.0));
            bar.set_valign(gtk::Align::End);
            bar.set_halign(gtk::Align::Fill);
            bar.add_css_class("accent");
            bar.add_css_class("rex-ep-progress");
            overlay.add_overlay(&bar);
        }

        thumb_frame.set_child(Some(overlay.upcast_ref::<gtk::Widget>()));
        card.append(&thumb_frame);

        // Text metadata area
        let text_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(3)
            .margin_start(2)
            .margin_end(2)
            .build();

        let title_label = gtk::Label::builder()
            .label(&ep.name)
            .halign(gtk::Align::Start)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(28)
            .build();
        title_label.add_css_class("rex-ep-title");
        text_box.append(&title_label);

        let mut meta_parts: Vec<String> = Vec::new();
        if let Some(ticks) = ep.run_time_ticks.filter(|&t| t > 0) {
            meta_parts.push(format_duration((ticks / 10_000_000) as i64));
        }
        if let Some(date) = ep.premiere_date {
            meta_parts.push(date.format("%Y-%m-%d").to_string());
        }
        if !meta_parts.is_empty() {
            let meta_label = gtk::Label::builder()
                .label(meta_parts.join(" · "))
                .halign(gtk::Align::Start)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            meta_label.add_css_class("dimmed");
            meta_label.add_css_class("caption");
            meta_label.add_css_class("numeric");
            text_box.append(&meta_label);
        }

        if let Some(overview) = ep
            .overview
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let ov = gtk::Label::builder()
                .label(overview)
                .halign(gtk::Align::Start)
                .xalign(0.0)
                .wrap(true)
                .lines(2)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(32)
                .build();
            ov.add_css_class("rex-ep-overview");
            text_box.append(&ov);
        }

        card.append(&text_box);

        // Single click selects episode; double click plays immediately
        let click = gtk::GestureClick::new();
        click.set_button(1);
        let ep_id = ep.id.clone();
        click.connect_released(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_, n_press, _, _| {
                obj.set_selected_episode_id(Some(&ep_id));
                if n_press >= 2 {
                    obj.emit_by_name::<()>("episode-play-requested", &[&ep_id]);
                } else {
                    obj.emit_by_name::<()>("episode-activated", &[&ep_id]);
                }
            }
        ));
        card.add_controller(click);

        card
    }

    pub fn connect_season_changed<F: Fn(&Self, u32) + 'static>(
        &self, f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "season-changed",
            false,
            glib::closure_local!(move |panel: &Self, idx: u32| {
                f(panel, idx);
            }),
        )
    }

    pub fn connect_season_view_more<F: Fn(&Self, u32) + 'static>(
        &self, f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "season-view-more",
            false,
            glib::closure_local!(move |panel: &Self, idx: u32| {
                f(panel, idx);
            }),
        )
    }

    pub fn connect_episode_activated<F: Fn(&Self, &str) + 'static>(
        &self, f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "episode-activated",
            false,
            glib::closure_local!(move |panel: &Self, id: &str| {
                f(panel, id);
            }),
        )
    }

    pub fn connect_episode_play_requested<F: Fn(&Self, &str) + 'static>(
        &self, f: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "episode-play-requested",
            false,
            glib::closure_local!(move |panel: &Self, id: &str| {
                f(panel, id);
            }),
        )
    }
}
