use std::{
    cell::{
        Cell,
        RefCell,
    },
    collections::BTreeMap,
    rc::Rc,
};

use adw::prelude::*;
use gettextrs::gettext;
use gtk::{
    gio,
    glib,
};

use super::playback_selectors::ItemPlaybackSelectors;
use crate::{
    client::{
        picture_source::PictureSource,
        structs::MediaSource,
    },
    ui::{
        provider::tu_item::TuItem,
        widgets::{
            faded_backdrop::FadedBackdrop,
            fixed_bin::FixedBin,
            image_paintable,
            logo as logo_widget,
            picture_loader::PictureLoader,
            tu_item::{
                CardOptions,
                select_picture_source,
            },
        },
    },
};

const HERO_LOGO_MAX_WIDTH: f32 = 420.0;
const HERO_LOGO_MAX_HEIGHT: f32 = 104.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HeroInfoSlot {
    Tagline,
    EpisodeLine,
    MetaRow,
    SpecRow,
    Overview,
}

struct BackdropParts {
    faded: FadedBackdrop,
    revealer: gtk::Revealer,
    picture: gtk::Picture,
}

struct PlayButtonParts {
    button: gtk::Button,
    button_content: adw::ButtonContent,
    run_time_ticks: Rc<Cell<u64>>,
    position_ticks: Rc<Cell<u64>>,
}

/// Manages all dynamic, on-demand hero widgets for [`super::ItemPage`] so
/// unused controls (backdrop, ClearLogo, play button, video/subtitle selectors,
/// spinner, optional metadata lines) are never instantiated unless needed.
pub struct ItemHero {
    hero_overlay: gtk::Overlay,
    hero_content_box: gtk::Box,
    hero_info_box: gtk::Box,
    title_row: gtk::Box,
    actions_row: gtk::Box,
    poster_frame: FixedBin,
    poster_bin: adw::Bin,

    backdrop: RefCell<Option<BackdropParts>>,
    logo: RefCell<Option<FixedBin>>,
    spinner: RefCell<Option<adw::Spinner>>,
    info_slots: RefCell<BTreeMap<HeroInfoSlot, gtk::Widget>>,
    play_button: RefCell<Option<PlayButtonParts>>,
    playback_selectors: RefCell<Option<ItemPlaybackSelectors>>,
}

impl ItemHero {
    pub fn new(
        hero_overlay: gtk::Overlay, hero_content_box: gtk::Box, hero_info_box: gtk::Box,
        title_row: gtk::Box, actions_row: gtk::Box, poster_frame: FixedBin, poster_bin: adw::Bin,
    ) -> Self {
        Self {
            hero_overlay,
            hero_content_box,
            hero_info_box,
            title_row,
            actions_row,
            poster_frame,
            poster_bin,
            backdrop: RefCell::new(None),
            logo: RefCell::new(None),
            spinner: RefCell::new(None),
            info_slots: RefCell::new(BTreeMap::new()),
            play_button: RefCell::new(None),
            playback_selectors: RefCell::new(None),
        }
    }

    pub fn set_poster_size(&self, width: i32, height: i32) {
        self.poster_frame.set_fixed_size(width, height);
    }

    pub fn set_poster(&self, item: &TuItem, options: CardOptions) {
        let Some(source) = select_picture_source(item, options) else {
            return;
        };
        if let Some(loader) = self.poster_bin.child().and_downcast::<PictureLoader>() {
            loader.reload_source(source);
        } else {
            let loader = PictureLoader::new_for_source(source);
            self.poster_bin.set_child(Some(&loader));
        }
    }

    pub fn has_backdrop(&self) -> bool {
        self.backdrop.borrow().is_some()
    }

    pub fn set_backdrop_file(&self, file: &gio::File) {
        let mut slot = self.backdrop.borrow_mut();
        let parts = slot.get_or_insert_with(|| {
            let picture = gtk::Picture::builder()
                .content_fit(gtk::ContentFit::Cover)
                .hexpand(true)
                .vexpand(true)
                .can_target(false)
                .build();
            let revealer = gtk::Revealer::builder()
                .transition_type(gtk::RevealerTransitionType::Crossfade)
                .transition_duration(500)
                .reveal_child(false)
                .child(&picture)
                .build();
            let faded = FadedBackdrop::new();
            faded.set_fade_height(360);
            faded.set_valign(gtk::Align::Start);
            faded.set_hexpand(true);
            faded.set_child(Some(revealer.upcast_ref::<gtk::Widget>()));
            faded.set_anchor(Some(&self.actions_row));

            self.hero_overlay.set_child(Some(&faded));
            BackdropParts {
                faded,
                revealer,
                picture,
            }
        });

        if let Ok(texture) = image_paintable::decode_texture_from_file(file) {
            parts.picture.set_paintable(Some(&texture));
        } else {
            parts.picture.set_file(Some(file));
        }
        parts.revealer.set_reveal_child(true);
    }

    pub fn queue_backdrop_draw(&self) {
        if let Some(parts) = self.backdrop.borrow().as_ref() {
            parts.faded.queue_draw();
        }
    }

    fn set_title_text_visible(&self, visible: bool) {
        if let Some(label) = self
            .title_row
            .first_child()
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_visible(visible);
        }
    }

    pub async fn set_logo_from_source(&self, source: Option<PictureSource>) {
        if let Some(old) = self.logo.borrow_mut().take() {
            self.hero_info_box.remove(&old);
        }
        self.set_title_text_visible(true);

        let Some(source) = source else {
            return;
        };

        let logo_frame = glib::Object::new::<FixedBin>();
        logo_frame.set_halign(gtk::Align::Start);
        logo_frame.set_valign(gtk::Align::End);
        logo_frame.set_hexpand(false);
        logo_frame.set_vexpand(false);
        logo_frame.set_visible(false);
        logo_frame.add_css_class("item-hero-logo");

        let title_row = self.title_row.clone();
        let frame_weak = logo_frame.downgrade();
        let revealer = logo_widget::set_logo_with_loaded(source, move |(iw, ih)| {
            let Some(frame) = frame_weak.upgrade() else {
                return;
            };
            let iw = iw.max(1) as f32;
            let ih = ih.max(1) as f32;
            let scale = (HERO_LOGO_MAX_WIDTH / iw)
                .min(HERO_LOGO_MAX_HEIGHT / ih)
                .min(1.0);
            let w = (iw * scale).round().max(1.0) as i32;
            let h = (ih * scale).round().max(1.0) as i32;
            frame.set_fixed_size(w, h);
            frame.set_visible(true);
            if let Some(label) = title_row
                .first_child()
                .and_then(|child| child.downcast::<gtk::Label>().ok())
            {
                label.set_visible(false);
            }
        })
        .await;

        logo_frame.set_child(Some(revealer.upcast_ref::<gtk::Widget>()));
        self.hero_info_box.prepend(&logo_frame);
        *self.logo.borrow_mut() = Some(logo_frame);
    }

    pub fn set_loading(&self, loading: bool) {
        let mut slot = self.spinner.borrow_mut();
        if loading {
            if slot.is_none() {
                let spinner = adw::Spinner::new();
                self.title_row.append(&spinner);
                *slot = Some(spinner);
            }
        } else if let Some(spinner) = slot.take() {
            self.title_row.remove(&spinner);
        }
    }

    fn insert_info_slot(&self, slot: HeroInfoSlot, widget: gtk::Widget) {
        let mut slots = self.info_slots.borrow_mut();
        if let Some(old) = slots.remove(&slot) {
            self.hero_info_box.remove(&old);
        }
        let prev = slots
            .range(..slot)
            .next_back()
            .map(|(_, w)| w.clone())
            .unwrap_or_else(|| self.title_row.clone().upcast());
        self.hero_info_box.insert_child_after(&widget, Some(&prev));
        slots.insert(slot, widget);
    }

    fn remove_info_slot(&self, slot: HeroInfoSlot) {
        if let Some(old) = self.info_slots.borrow_mut().remove(&slot) {
            self.hero_info_box.remove(&old);
        }
    }

    pub fn set_tagline(&self, text: Option<&str>) {
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            self.remove_info_slot(HeroInfoSlot::Tagline);
            return;
        };

        if let Some(label) = self
            .info_slots
            .borrow()
            .get(&HeroInfoSlot::Tagline)
            .and_then(|w| w.downcast_ref::<gtk::Label>().cloned())
        {
            label.set_text(text);
            return;
        }

        let label = gtk::Label::builder()
            .label(text)
            .halign(gtk::Align::Start)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        label.add_css_class("heading");
        label.add_css_class("dimmed");
        self.insert_info_slot(HeroInfoSlot::Tagline, label.upcast());
    }

    pub fn set_episode_line(&self, text: Option<&str>) {
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            self.remove_info_slot(HeroInfoSlot::EpisodeLine);
            return;
        };

        if let Some(label) = self
            .info_slots
            .borrow()
            .get(&HeroInfoSlot::EpisodeLine)
            .and_then(|w| w.downcast_ref::<gtk::Label>().cloned())
        {
            label.set_text(text);
            return;
        }

        let label = gtk::Label::builder()
            .label(text)
            .halign(gtk::Align::Start)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        label.add_css_class("title-4");
        self.insert_info_slot(HeroInfoSlot::EpisodeLine, label.upcast());
    }

    pub fn set_meta(
        &self, community_rating: Option<f32>, critic_rating: Option<f32>,
        official_rating: Option<&str>, summary: &str,
    ) {
        let community_rating = community_rating.filter(|r| *r > 0.0);
        let critic_rating = critic_rating.filter(|r| *r > 0.0);
        let official_rating = official_rating.map(str::trim).filter(|s| !s.is_empty());
        let summary = summary.trim();

        if community_rating.is_none()
            && critic_rating.is_none()
            && official_rating.is_none()
            && summary.is_empty()
        {
            self.remove_info_slot(HeroInfoSlot::MetaRow);
            return;
        }

        let row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Center)
            .spacing(8)
            .build();

        if let Some(rating) = community_rating {
            let rating_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .valign(gtk::Align::Center)
                .spacing(4)
                .build();
            rating_box.add_css_class("item-score-chip");
            rating_box.add_css_class("community");
            let star = gtk::Image::from_icon_name("starred-symbolic");
            star.set_pixel_size(12);
            star.add_css_class("item-score-star");
            let crating = gtk::Label::new(Some(&format!("{rating:.1}")));
            crating.add_css_class("caption-heading");
            crating.add_css_class("numeric");
            rating_box.append(&star);
            rating_box.append(&crating);
            row.append(&rating_box);
        }

        if let Some(critic) = critic_rating {
            let critic_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .valign(gtk::Align::Center)
                .spacing(4)
                .build();
            critic_box.add_css_class("item-score-chip");
            critic_box.add_css_class("critic");
            let tag = gtk::Label::new(Some("RT"));
            tag.add_css_class("caption-heading");
            tag.add_css_class("item-critic-tag");
            let value = gtk::Label::new(Some(&format!("{}%", critic.round() as u32)));
            value.add_css_class("caption-heading");
            value.add_css_class("numeric");
            critic_box.append(&tag);
            critic_box.append(&value);
            row.append(&critic_box);
        }

        if let Some(orating_text) = official_rating {
            let orating = gtk::Label::new(Some(orating_text));
            orating.add_css_class("caption-heading");
            orating.add_css_class("item-rating-badge");
            row.append(&orating);
        }

        if !summary.is_empty() {
            let line2 = gtk::Label::builder()
                .label(summary)
                .halign(gtk::Align::Start)
                .valign(gtk::Align::Center)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            line2.add_css_class("dimmed");
            line2.add_css_class("numeric");
            line2.add_css_class("item-meta-summary");
            row.append(&line2);
        }

        self.insert_info_slot(HeroInfoSlot::MetaRow, row.upcast());
    }

    pub fn set_media_specs(&self, media_sources: &[MediaSource]) {
        let Some(source) = media_sources.first() else {
            self.remove_info_slot(HeroInfoSlot::SpecRow);
            return;
        };

        let mut badges: Vec<String> = Vec::new();

        if let Some(video) = source
            .media_streams
            .iter()
            .find(|s| s.stream_type == "Video")
        {
            let width = video.width.unwrap_or(0);
            let height = video.height.unwrap_or(0);
            if width >= 3800 || height >= 2000 {
                badges.push("4K".to_owned());
            } else if width >= 2500 || height >= 1400 {
                badges.push("1440p".to_owned());
            } else if width >= 1800 || height >= 1000 {
                badges.push("1080p".to_owned());
            } else if width >= 1200 || height >= 700 {
                badges.push("720p".to_owned());
            }

            let range_type = video
                .video_range_type
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            let range = video
                .video_range
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            let display = video
                .display_title
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            let transfer = video
                .color_transfer
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();

            if range_type.contains("dovi") || display.contains("dolby vision") {
                badges.push("Dolby Vision".to_owned());
            } else if range_type.contains("hdr10plus") || display.contains("hdr10+") {
                badges.push("HDR10+".to_owned());
            } else if range_type.contains("hdr10")
                || display.contains("hdr10")
                || transfer == "smpte2084"
            {
                badges.push("HDR10".to_owned());
            } else if range_type.contains("hlg") || transfer == "arib-std-b67" {
                badges.push("HLG".to_owned());
            } else if range == "hdr" || display.contains("hdr") {
                badges.push("HDR".to_owned());
            }

            if let Some(codec) = video.codec.as_deref() {
                let codec_label = match codec.to_ascii_lowercase().as_str() {
                    "hevc" | "h265" => Some("HEVC"),
                    "av1" => Some("AV1"),
                    "h264" | "avc" => Some("H.264"),
                    "vp9" => Some("VP9"),
                    _ => None,
                };
                if let Some(label) = codec_label {
                    badges.push(label.to_owned());
                }
            }
        }

        if let Some(audio) = source
            .media_streams
            .iter()
            .find(|s| s.stream_type == "Audio")
        {
            let display = audio
                .display_title
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            let profile = audio
                .profile
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase();
            let codec = audio.codec.as_deref().unwrap_or("").to_ascii_lowercase();

            if display.contains("atmos") || profile.contains("atmos") {
                badges.push("Dolby Atmos".to_owned());
            } else if codec == "truehd" {
                badges.push("TrueHD".to_owned());
            } else if display.contains("dts-hd") || profile.contains("dts-hd") {
                badges.push("DTS-HD".to_owned());
            } else if codec == "flac" {
                badges.push("FLAC".to_owned());
            } else if codec == "eac3" {
                badges.push("DD+".to_owned());
            } else if codec == "ac3" {
                badges.push("DD".to_owned());
            }

            if let Some(channels) = audio.channels {
                match channels {
                    8.. => badges.push("7.1".to_owned()),
                    6 => badges.push("5.1".to_owned()),
                    _ => {}
                }
            }
        }

        if badges.is_empty() {
            self.remove_info_slot(HeroInfoSlot::SpecRow);
            return;
        }

        let row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .halign(gtk::Align::Start)
            .spacing(6)
            .build();
        for badge_text in badges {
            let label = gtk::Label::new(Some(&badge_text));
            label.add_css_class("item-spec-badge");
            label.add_css_class("numeric");
            row.append(&label);
        }
        self.insert_info_slot(HeroInfoSlot::SpecRow, row.upcast());
    }

    pub fn set_overview(&self, text: Option<&str>, max_lines: i32) {
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            self.remove_info_slot(HeroInfoSlot::Overview);
            return;
        };

        if let Some(label) = self
            .info_slots
            .borrow()
            .get(&HeroInfoSlot::Overview)
            .and_then(|w| w.downcast_ref::<gtk::Label>().cloned())
        {
            label.set_text(text);
            label.set_tooltip_text(Some(text));
            label.set_lines(max_lines);
            return;
        }

        let attrs = gtk::pango::AttrList::new();
        attrs.insert(gtk::pango::AttrFloat::new_scale(0.95));

        let label = gtk::Label::builder()
            .label(text)
            .tooltip_text(text)
            .halign(gtk::Align::Fill)
            .xalign(0.0)
            .wrap(true)
            .lines(max_lines)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .attributes(&attrs)
            .build();
        label.add_css_class("dimmed");
        self.insert_info_slot(HeroInfoSlot::Overview, label.upcast());
    }

    pub fn ensure_play_button(&self, initial_sensitive: bool, on_click: impl Fn() + 'static) {
        let mut slot = self.play_button.borrow_mut();
        if slot.is_some() {
            return;
        }

        let button_content = adw::ButtonContent::builder()
            .icon_name("media-playback-start-symbolic")
            .label(gettext("Play"))
            .use_underline(true)
            .build();
        let finishes_at = gtk::Label::new(None);

        let stack = gtk::Stack::builder()
            .transition_type(gtk::StackTransitionType::Crossfade)
            .build();
        stack.add_child(&button_content);
        stack.add_child(&finishes_at);

        let button = gtk::Button::builder()
            .halign(gtk::Align::Start)
            .width_request(220)
            .height_request(46)
            .sensitive(initial_sensitive)
            .child(&stack)
            .build();
        button.add_css_class("suggested-action");
        button.add_css_class("pill");
        button.connect_clicked(move |_| on_click());

        let run_time_ticks = Rc::new(Cell::new(0u64));
        let position_ticks = Rc::new(Cell::new(0u64));

        let motion = gtk::EventControllerMotion::new();
        motion.connect_enter(glib::clone!(
            #[weak]
            stack,
            #[weak]
            finishes_at,
            #[strong]
            run_time_ticks,
            #[strong]
            position_ticks,
            move |_, _, _| {
                let total = run_time_ticks.get();
                let pos = position_ticks.get();
                if total == 0 || total <= pos {
                    return;
                }
                let Some(remaining_ns) = (total - pos)
                    .checked_mul(100)
                    .and_then(|ns| i64::try_from(ns).ok())
                else {
                    return;
                };
                let remaining_seconds = chrono::Duration::nanoseconds(remaining_ns).num_seconds();
                let target = chrono::Local::now() + chrono::Duration::seconds(remaining_seconds);
                finishes_at.set_text(
                    &gettext("Finishes at {time}")
                        .replace("{time}", &target.format("%H:%M").to_string()),
                );
                stack.set_visible_child(&finishes_at);
            }
        ));
        motion.connect_leave(glib::clone!(
            #[weak]
            stack,
            #[weak]
            button_content,
            move |_| {
                stack.set_visible_child(&button_content);
            }
        ));
        button.add_controller(motion);

        self.actions_row.prepend(&button);
        *slot = Some(PlayButtonParts {
            button,
            button_content,
            run_time_ticks,
            position_ticks,
        });
    }

    pub fn set_play_label(&self, label: &str) {
        if let Some(parts) = self.play_button.borrow().as_ref() {
            parts.button_content.set_label(label);
        }
    }

    pub fn set_play_sensitive(&self, sensitive: bool) {
        if let Some(parts) = self.play_button.borrow().as_ref() {
            parts.button.set_sensitive(sensitive);
        }
    }

    pub fn is_play_sensitive(&self) -> bool {
        self.play_button
            .borrow()
            .as_ref()
            .is_some_and(|parts| parts.button.is_sensitive())
    }

    pub fn set_finishes_at(&self, run_time_ticks: u64, position_ticks: u64) {
        if let Some(parts) = self.play_button.borrow().as_ref() {
            parts.run_time_ticks.set(run_time_ticks);
            parts.position_ticks.set(position_ticks);
        }
    }

    pub fn ensure_playback_selectors(&self) -> ItemPlaybackSelectors {
        let mut slot = self.playback_selectors.borrow_mut();
        slot.get_or_insert_with(|| {
            let selectors = ItemPlaybackSelectors::new();
            self.hero_content_box.append(&selectors);
            selectors
        })
        .clone()
    }

    pub fn playback_selectors(&self) -> Option<ItemPlaybackSelectors> {
        self.playback_selectors.borrow().clone()
    }
}
