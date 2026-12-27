use crate::content::{EMAIL, GITHUB, Project};
use crate::sections::*;
use leptos::prelude::*;
use leptos_meta::{Meta, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="theme-color" content="#101512"/>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body><App/></body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href=concat!("/pkg/rjay-portfolio.css?v=", env!("PORTFOLIO_STYLE_VERSION"))/>
        <Router>
            <Routes fallback=NotFound><Route path=StaticSegment("") view=Home/></Routes>
        </Router>
    }
}

#[component]
fn Header() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <a class="skip-link" href="#main">"Skip to content"</a>
        <header class="header" on:keydown=move |event| {
            if event.key() == "Escape" { open.set(false); }
        }>
            <div class="container nav-wrap">
                <a href="/" class="wordmark" aria-label="Racker Joy Jugalbot home">
                    <span class="brand-icon" aria-hidden="true">"rs"<span>"."</span></span>
                    <span>"RACKER JOY JUGALBOT"<small>"RUST / SYSTEMS / INFRASTRUCTURE"</small></span>
                </a>
                <button class="menu-toggle" aria-label="Toggle navigation" aria-controls="navigation"
                    aria-expanded=move || open.get().to_string()
                    on:click=move |_| open.update(|value| *value = !*value)>
                    {move || if open.get() { "Close −" } else { "Menu +" }}
                </button>
                <nav id="navigation" class:open=move || open.get() aria-label="Main navigation">
                    {[( "About", "/#about"), ("Projects", "/#projects"), ("Open Source", "/#open-source"), ("Experience", "/#experience")]
                    .into_iter().map(|(name, href)| view! {
                        <a href=href on:click=move |_| open.set(false)>{name}</a>
                    }).collect_view()}
                    <a class="nav-contact" href="/#contact" on:click=move |_| open.set(false)>"Contact Me "<span aria-hidden="true">"↗"</span></a>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn Home() -> impl IntoView {
        #[cfg(feature = "hydrate")]
        Effect::new(|_| crate::motion::start());
    view! {
        <Title text="Racker Joy Jugalbot — Rust Systems & Infrastructure Engineer"/>
        <Meta name="description" content="Racker Joy Jugalbot is a Rust Systems & Infrastructure Engineer in Davao City, Philippines, focused on backend systems, developer tooling, blockchain infrastructure, and open-source engineering."/>
        <Meta property="og:title" content="Racker Joy Jugalbot — Rust Systems & Infrastructure Engineer"/>
        <Meta property="og:description" content="Rust systems engineering, backend infrastructure, developer tooling, and selected open-source contributions."/>
        <Meta property="og:type" content="website"/>
        <Meta name="twitter:card" content="summary"/>
        <Header/>
        <main id="main">
            <Hero/>
            <About/>
            <Projects/>
            <OpenSource/>
            <ExperienceSection/>
            <Contact/>
        </main>
        <Footer/>
    }
}

#[component]
fn Hero() -> impl IntoView {
    view! {
        <section class="hero container" aria-labelledby="hero-title">
            <div class="hero-copy katang-reveal">
                <p class="eyebrow"><span class="live-dot" aria-hidden="true"></span>"OPEN TO ENGINEERING OPPORTUNITIES"</p>
                <p class="hero-role">"Rust Systems & Infrastructure Engineer"</p>
                <h1 id="hero-title">"Building Reliable"<br/>"Systems &"<br/><em>"Developer Tools."</em></h1>
                <p class="hero-intro">"I’m Racker Joy Jugalbot, a Rust Systems & Infrastructure Engineer focused on backend systems, developer tooling, and blockchain infrastructure. I contribute to established open-source projects and care about correctness, maintainability, and production reliability."</p>
                <div class="hero-actions">
                    <a class="button primary" href="#projects">"View Engineering Work "<span aria-hidden="true">"↗"</span></a>
                    <a class="button secondary" href=GITHUB>"GitHub "<span aria-hidden="true">"↗"</span></a>
                    <a class="text-link" href="#contact">"Contact Me "<span aria-hidden="true">"→"</span></a>
                </div>
                <p class="location"><span aria-hidden="true">"◎"</span>" Davao City, Philippines"<span class="location-divider" aria-hidden="true">"/"</span>"Open source. Systems engineering."</p>
            </div>
            <div class="hero-system katang-reveal">
                <figure class="hero-portrait">
                    <div class="portrait-frame"><img src="/rjay-solamo.jpg" alt="Portrait of Racker Joy Jugalbot" width="208" height="236" fetchpriority="high"/></div>
                    <figcaption><span>"RACKER JOY JUGALBOT"</span><p>"Software. Systems."<br/>"The layers underneath."</p><span class="mono muted">"Davao City · Philippines"</span></figcaption>
                </figure>
            </div>
        </section>
        <div class="tech-strip"><div class="container"><span class="mono">"ENGINEERING TOOLKIT"</span>
            {["Rust", "Tokio", "Axum", "PostgreSQL", "Linux", "Docker", "Solana", "EVM"].into_iter().map(|technology| view! {
                <span class="tech" class:rust-accent=technology == "Rust"><span aria-hidden="true">"◇ "</span>{technology}</span>
            }).collect_view()}
        </div></div>
        <div class="container supporting-statement katang-reveal"><p>"I build software where "<span>"correctness, reliability,"</span>" and "<span>"maintainability"</span>" matter."</p><p>"My work spans Rust backend systems, developer tooling, blockchain infrastructure, and open-source engineering. I focus on understanding systems deeply, finding root causes, making scoped improvements, and verifying behavior with tests."</p></div>
    }
}

#[component]
pub(crate) fn SectionHeading(
    number: &'static str,
    label: &'static str,
    title: &'static str,
    id: &'static str,
) -> impl IntoView {
    view! {
        <div class="eyebrow section-label"><span>{number}"/"</span>{label}</div>
        <h2 id=id>{title}</h2>
    }
}

#[component]
pub(crate) fn ProjectCard(project: Project, index: usize) -> impl IntoView {
    view! {
        <article class="project-card katang-reveal">
            <div class=format!("project-visual {}", project.visual) aria-hidden="true">
                <div class="visual-top"><span>{format!("PROJECT {:02}", index + 1)}</span><span>{project.category}</span></div>
                {match project.visual {
                    "reputation" => view! {
                        <div class="project-flow"><span>"INSPECT"</span><i>"→"</i><strong>"PLAN"</strong><i>"→"</i><span>"VERIFY"</span></div>
                        <p class="visual-caption">"REPOSITORY INTELLIGENCE / CONTROLLED ENGINEERING"</p>
                    }.into_any(),
                    "governance" => view! {
                        <div class="project-flow"><span>"CHAIN DATA"</span><i>"→"</i><strong>"INDEX"</strong><i>"→"</i><span>"TRACE"</span></div>
                        <p class="visual-caption">"ON-CHAIN ACTIVITY / INVESTIGATION CONTEXT"</p>
                    }.into_any(),
                    "payment" => view! {
                        <div class="project-flow"><span>"CORE"</span><i>"→"</i><strong>"MOTION"</strong><i>"→"</i><span>"RENDER"</span></div>
                        <p class="visual-caption">"DETERMINISTIC ANIMATION / CROSS-PLATFORM RENDERING"</p>
                    }.into_any(),
                    "credential" => view! {
                        <div class="project-flow"><span>"KEY INPUT"</span><i>"→"</i><strong>"SOUND"</strong><i>"→"</i><span>"OUTPUT"</span></div>
                        <p class="visual-caption">"MECHANICAL SOUND / PRIVACY-FIRST INPUT"</p>
                    }.into_any(),
                    _ => view! {
                        <div class="project-flow"><span>"BUILD"</span><i>"→"</i><strong>"TEST"</strong><i>"→"</i><span>"IMPROVE"</span></div>
                        <p class="visual-caption">"SOFTWARE ENGINEERING / ITERATIVE DEVELOPMENT"</p>
                    }.into_any(),
                }}
            </div>
            <div class="project-body">
                <p class="status">{project.status}</p>
                <h3>{project.name}</h3>
                <p class="project-description">{project.description}</p>
                <h4 class="feature-label">"Design scope"</h4>
                <ul class="feature-list">{project.features.iter().map(|feature| view! { <li>{*feature}</li> }).collect_view()}</ul>
                <p class="project-note">{project.note}</p>
                <div class="tags">{project.stack.iter().map(|technology| view! { <span class:rust-accent=*technology == "Rust">{*technology}</span> }).collect_view()}</div>
                <div class="project-links">
                    {project.repository.map(|href| view! { <a href=href aria-label=format!("View {} repository on GitHub", project.name)>"Repository ↗"</a> })}
                    {project.demo.map(|href| view! { <a href=href aria-label=format!("Open {} demo", project.name)>"Demo ↗"</a> })}
                </div>
                {project.related_source.map(|(label, href)| view! { <a class="related-source" href=href>{label}" ↗"</a> })}
            </div>
        </article>
    }
}

#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="footer"><div class="container">
            <div class="footer-top"><div><a href="/" class="footer-name">"RACKER JOY JUGALBOT"</a><p>"Rust Systems & Infrastructure Engineer"</p><p class="muted">"Backend engineering · Developer tooling · Blockchain infrastructure · Open source"</p></div><a class="text-link" href="#main">"Back to top ↑"</a></div>
            <nav aria-label="Footer navigation">
                {[("About", "/#about"), ("Projects", "/#projects"), ("Open Source", "/#open-source"), ("Experience", "/#experience"), ("Contact", "/#contact"), ("GitHub", GITHUB)].into_iter().map(|(label, href)| view! { <a href=href>{label}</a> }).collect_view()}
            </nav>
            <div class="footer-bottom"><span>"© 2026 Racker Joy Jugalbot. All rights reserved."</span><a href=format!("mailto:{EMAIL}")>"Say hello ↗"</a></div>
        </div></footer>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }
    view! {
        <Title text="Page not found — Racker Joy Jugalbot"/>
        <Meta name="robots" content="noindex"/>
        <Header/>
        <main id="main" class="container not-found">
            <div class="eyebrow">"404 / PAGE NOT FOUND"</div>
            <h1>"A path yet to be built."</h1>
            <p>"This page doesn’t exist. Head back to the portfolio to explore my work."</p>
            <a class="button primary" href="/">"Back to home ↗"</a>
        </main>
        <Footer/>
    }
}
