use leptos::{html::Dialog, prelude::*};
use portfolio::{Direction, PHOTOS, adjacent};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="wrap">
            <header class="header">
                <a class="brand" href="#home">"U-Masaki-ta"<span style="color:var(--accent)">"."</span></a>
                <nav class="nav" aria-label="メインナビゲーション">
                    <a href="#works">"Works"</a>
                    <a href="#photos">"Photos"</a>
                    <a href="#about">"About"</a>
                    <a href="https://github.com/U-Masaki-ta">"GitHub ↗"</a>
                </nav>
            </header>
            <main id="home">
                <section class="hero" aria-labelledby="hero-title">
                    <div>
                        <p class="eyebrow">"U-Masaki-ta / Portfolio"</p>
                        <h1 id="hero-title">"作品と写真"</h1>
                        <p>"個人で開発したアプリと、旅や日常で撮った写真をまとめています。"</p>
                    </div>
                    <div class="hero-index" aria-label="目次">
                        <img src="photos/wheel.jpg" alt="青空と観覧車" style="width:100%;height:auto;margin:0 0 11px;"/>
                        <a href="#works"><span>"01"</span>"個人開発"<span>"↘"</span></a>
                        <a href="#photos"><span>"02"</span>"写真"<span>"↘"</span></a>
                    </div>
                </section>
                <Works/>
                <Gallery/>
                <section class="section" id="about" aria-labelledby="about-title">
                    <div class="section-head"><div>
                        <div class="eyebrow">"03 / About"</div>
                        <h2 id="about-title">"このサイトについて"</h2>
                    </div></div>
                    <a href="https://github.com/U-Masaki-ta"
                        aria-label="GitHubプロフィール U-Masaki-ta"
                        style="display:inline-flex;align-items:center;gap:12px;margin:0 0 26px;text-decoration:none;color:inherit;">
                        <img src="https://avatars.githubusercontent.com/u/57409339?v=4"
                            alt="" width="48" height="48" loading="lazy" referrerpolicy="no-referrer"
                            style="width:48px;height:48px;object-fit:cover;border-radius:50%;border:1px solid var(--line);"/>
                        <span style="display:block;line-height:1.4;">
                            <strong style="font-family:Georgia,serif;font-size:18px;font-weight:500;">"U-Masaki-ta"</strong>
                            <small style="display:block;font-size:12px;color:var(--muted);">"GitHub プロフィール ↗"</small>
                        </span>
                    </a>
                    <div class="about">
                        <article class="about-panel"><h3>"Development"</h3><p>"個人開発を楽しみながら、日々の暮らしに使えるWebアプリを制作しています。"</p></article>
                        <article class="about-panel"><h3>"Photography"</h3><p>"旅先の風景や街の光など、心に残ったものを写真に収めています。"</p></article>
                    </div>
                </section>
            </main>
            <footer class="footer"><span>"© U-Masaki-ta"</span><a href="https://github.com/U-Masaki-ta">"GitHub ↗"</a></footer>
        </div>
    }
}

#[component]
fn Works() -> impl IntoView {
    view! {
        <section class="section" id="works" aria-labelledby="works-title">
            <div class="section-head">
                <div><div class="eyebrow">"01 / Works"</div><h2 id="works-title">"個人開発"</h2></div>
                <p>"制作したアプリ"</p>
            </div>
            <article class="project">
                <div class="map-preview">
                    <div class="project-mark"><span>"Tr"</span><span>"Album"</span><small>"TRAVEL JOURNAL"</small></div>
                </div>
                <div class="project-body">
                    <span class="badge">"WEB APP / 個人開発"</span>
                    <h3>"TrAlbum"</h3>
                    <p>"旅の思い出を、写真・地図・日付でまとめる旅行記録アプリ。訪れたスポットやGPS記録を振り返り、旅ごとの記録を整理できます。"</p>
                    <div class="tags"><span>"Flutter"</span><span>"Dart"</span><span>"Firebase"</span><span>"Web"</span></div>
                    <a class="card-link" href="https://tralbum.web.app/">"アプリを開く ↗"</a>
                </div>
            </article>
        </section>
    }
}

#[component]
fn Gallery() -> impl IntoView {
    let (selected, set_selected) = signal(None::<usize>);
    let viewer = NodeRef::<Dialog>::new();
    let cards = PHOTOS
        .iter()
        .enumerate()
        .map(|(index, photo)| {
            view! {
                <button
                    type="button"
                    class="photo"
                    aria-label=format!("{} を拡大", photo.title)
                    on:click=move |_| {
                        set_selected.set(Some(index));
                        if let Some(dialog) = viewer.get_untracked() {
                            if dialog.show_modal().is_err() {
                                set_selected.set(None);
                            }
                        } else {
                            set_selected.set(None);
                        }
                    }
                >
                    <img src=photo.src alt=photo.alt loading="lazy" style="width:100%;height:auto;aspect-ratio:auto;object-fit:contain;"/>
                    <span class="caption">{photo.title}<small>{photo.category}</small></span>
                </button>
            }
        })
        .collect_view();

    // ネイティブ dialog にフォーカス制御と Esc 閉じる動作を任せる。
    let move_photo = move |direction| {
        if let Some(index) = selected.get_untracked()
            && let Some(next) = adjacent(index, PHOTOS.len(), direction)
        {
            set_selected.set(Some(next));
        }
    };
    view! {
        <section class="section" id="photos" aria-labelledby="photos-title">
            <div class="section-head">
                <div><div class="eyebrow">"02 / Photography"</div><h2 id="photos-title">"写真ギャラリー"</h2></div>
                <p>"風景・街・旅"</p>
            </div>
            <div class="gallery">
                <Show when=|| PHOTOS.is_empty()>
                    <div class="gallery-empty">
                        <p>"写真は準備中です。"</p>
                    </div>
                </Show>
                {cards}
            </div>
            <dialog node_ref=viewer aria-labelledby="viewer-title"
                on:close=move |_| set_selected.set(None)
                on:keydown=move |ev: web_sys::KeyboardEvent| match ev.key().as_str() {
                    "ArrowLeft" => { ev.prevent_default(); move_photo(Direction::Previous); }
                    "ArrowRight" => { ev.prevent_default(); move_photo(Direction::Next); }
                    _ => {}
                }
            >
                <div class="viewer-header">
                    <strong id="viewer-title">{move || selected.get().and_then(|i| PHOTOS.get(i)).map(|p| p.title).unwrap_or("")}</strong>
                    <button type="button" autofocus=true on:click=move |_| {
                        if let Some(dialog) = viewer.get_untracked() { dialog.close(); }
                    }>"閉じる ×"</button>
                </div>
                {move || selected.get().and_then(|i| PHOTOS.get(i)).map(|photo| view! {
                    <img src=photo.src alt=photo.alt/>
                })}
                <div class="viewer-actions">
                    <button type="button" disabled=move || selected.get().and_then(|i| adjacent(i, PHOTOS.len(), Direction::Previous)).is_none() on:click=move |_| move_photo(Direction::Previous)>"前へ"</button>
                    <button type="button" disabled=move || selected.get().and_then(|i| adjacent(i, PHOTOS.len(), Direction::Next)).is_none() on:click=move |_| move_photo(Direction::Next)>"次へ"</button>
                </div>
            </dialog>
        </section>
    }
}
