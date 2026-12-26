use gtk::{
    Revealer,
    gio::prelude::FileExt,
    glib::{
        self,
        clone,
    },
    prelude::*,
};
use tracing::debug;

use crate::{
    client::picture_source::PictureSource,
    ui::widgets::image_paintable,
    utils::{
        resolve_picture_file,
        spawn,
        spawn_tokio,
    },
};

pub async fn set_logo(source: PictureSource) -> Revealer {
    set_logo_with_loaded(source, |_| {}).await
}

/// Loads a ClearLogo image using the cross-platform texture decoder (including
/// WebP fallback on Windows) and notifies `on_loaded` with the decoded pixel
/// dimensions once the paintable is attached.
pub async fn set_logo_with_loaded(
    source: PictureSource, on_loaded: impl FnOnce((i32, i32)) + 'static,
) -> Revealer {
    let image = gtk::Picture::new();
    image.set_halign(gtk::Align::Start);
    image.set_valign(gtk::Align::Center);
    image.set_content_fit(gtk::ContentFit::Contain);
    let revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::Crossfade)
        .child(&image)
        .reveal_child(false)
        .vexpand(false)
        .transition_duration(360)
        .build();

    spawn(clone!(
        #[weak]
        image,
        #[weak]
        revealer,
        async move {
            let Ok(file) = resolve_picture_file(source).await else {
                return;
            };
            debug!("Setting logo image: {}", file.uri());
            let decoded = spawn_tokio(async move {
                tokio::task::spawn_blocking(move || {
                    image_paintable::decode_texture_from_file(&file)
                })
                .await
                .ok()
                .and_then(Result::ok)
            })
            .await;

            if let Some(texture) = decoded {
                let dims = (texture.width(), texture.height());
                image.set_paintable(Some(&texture));
                revealer.set_reveal_child(true);
                on_loaded(dims);
            }
        }
    ));

    revealer
}
