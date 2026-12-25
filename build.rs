#[path = "src/design.rs"]
mod design;

fn main() -> std::io::Result<()> {
    use std::hash::{Hash, Hasher};

    println!("cargo:rerun-if-changed=src/design.rs");
    let output_directory = std::env::var_os("OUT_DIR")
        .ok_or_else(|| std::io::Error::other("Cargo did not provide OUT_DIR"))?;
    let output_path = std::path::PathBuf::from(output_directory).join("portfolio.css");
    let mut stylesheet = design::stylesheet();
    stylesheet.push_str(r#"
/* Editorial portfolio refinement — preserve the original forest-green palette. */
:root { color-scheme: dark; --bg:#101512; --panel:#151c17; --panel-raised:#1a231d; --text:#edf0e8; --muted:#a5b0a6; --line:#303d33; --green:#bbd9a2; --rust:#e4b48c; --mono:ui-monospace,"SFMono-Regular",Consolas,"Liberation Mono",monospace; --sans:Inter,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif; }
body { background:radial-gradient(ellipse at 78% 4%,rgba(187,217,162,.075),transparent 36rem),var(--bg); }
.header { position:sticky;top:0;z-index:20;background:rgba(16,21,18,.88);border-bottom-color:rgba(187,217,162,.16);backdrop-filter:blur(16px); }
.hero { min-height:min(780px,calc(100svh - 90px));padding-top:clamp(76px,9vw,132px);padding-bottom:clamp(76px,9vw,132px);grid-template-columns:minmax(0,1.08fr) minmax(360px,.92fr);gap:clamp(42px,6vw,96px); }
.hero h1 { max-width:760px;font-size:clamp(48px,6.15vw,88px);line-height:.99;letter-spacing:-.075em;font-weight:560;text-wrap:balance; }
.hero h1 em { color:var(--green); }
.hero-intro { max-width:590px;font-size:15px;line-height:1.95; }
.hero-role { margin-top:32px; }
.hero-system { display:flex;flex-direction:column;gap:18px; }
.hero-portrait { margin:0;padding:15px;border:1px solid var(--line);border-radius:8px;background:linear-gradient(145deg,rgba(26,35,29,.92),rgba(21,28,23,.55)); }
.portrait-frame { border-radius:5px; }
.tech-strip { position:relative;border-block-color:rgba(187,217,162,.18);background:rgba(21,28,23,.72); }
.tech-strip .tech { color:#d1d9cd; }.tech-strip .tech.rust-accent { color:var(--green); }
.supporting-statement { display:grid;grid-template-columns:1fr 1fr;gap:clamp(28px,7vw,110px);padding-top:clamp(46px,6vw,78px);padding-bottom:clamp(46px,6vw,78px); }
.supporting-statement>p:first-child { max-width:520px;font-size:clamp(22px,2.3vw,32px);line-height:1.45;letter-spacing:-.04em; }
.supporting-statement>p:first-child span { color:var(--green); }
.supporting-statement>p:last-child { max-width:650px;color:var(--muted);font-size:13px;line-height:1.9; }
.section { padding-top:clamp(76px,9vw,124px);padding-bottom:clamp(76px,9vw,124px); }
.section h2 { font-size:clamp(34px,4vw,54px);letter-spacing:-.06em;line-height:1.08; }
.section-top { align-items:end;gap:28px; }.section-description { max-width:690px; }
.projects { gap:24px; }
.project-card,.repository { border-color:var(--line);border-radius:7px;background:rgba(21,28,23,.78); }
.project-card { overflow:hidden;transition:transform .25s ease,border-color .25s ease,background .25s ease; }
.project-card:hover { transform:translateY(-4px);border-color:rgba(187,217,162,.55);background:#172119; }
.project-visual { min-height:190px;background-color:#151e18; }
.repository { transition:transform .22s ease,border-color .22s ease; }
.repository:hover { transform:translateY(-3px);border-color:rgba(187,217,162,.5); }
.architecture-flow .layer { border-radius:5px; }
.architecture-flow .layer[open] { background:rgba(187,217,162,.055); }
.tags span { border-color:#40503e; }
.button.primary { color:#172113;background:var(--green);border-color:var(--green); }
.button.primary:hover { color:#172113;background:#d0e8bb;border-color:#d0e8bb; }
.button.secondary { background:var(--panel);border-color:#52634b; }
.footer { border-top-color:rgba(187,217,162,.2); }
@keyframes portfolio-rise { from { opacity:0;transform:translateY(18px); } to { opacity:1;transform:translateY(0); } }
@media(max-width:980px) { .hero { min-height:auto;grid-template-columns:1fr;gap:48px; }.hero-system { max-width:720px; }.supporting-statement { gap:32px; } }
@media(max-width:700px) { .container { width:calc(100% - 40px); }.hero { padding-top:70px;padding-bottom:70px; }.hero h1 { font-size:clamp(43px,12vw,68px); }.supporting-statement { grid-template-columns:1fr; }.section { padding-top:68px;padding-bottom:68px; }}
@media(prefers-reduced-motion:reduce) { *,*::before,*::after { scroll-behavior:auto!important;animation-duration:.01ms!important;animation-iteration-count:1!important;transition-duration:.01ms!important; } }

/* Readability pass: raise small supporting text throughout the portfolio. */
body { font-size:16px; }
.eyebrow,.section-label { font-size:12px; }
.wordmark { font-size:13px; }
.wordmark small { font-size:10px; }
.header nav { font-size:14px; }
.hero-role { font-size:15px; }
.hero-intro,.supporting-statement>p:last-child,.section-description { font-size:16px; }
.location,.hero-portrait .muted { font-size:12px; }
.hero-portrait figcaption>span:first-child { font-size:12px; }
.button,.text-link { font-size:14px; }
.tech-strip .mono { font-size:12px; }
.tech { font-size:14px; }
.status,.visual-top,.feature-label,.project-note,.tags span,.related-source { font-size:12px; }
.project-description,.feature-list,.repository,.community-grid,.experience-row,.writing-row { font-size:15px; }
.footer-top p,.footer nav,.footer-bottom { font-size:13px; }
.small { font-size:13px; }
.observer-header p,.observer-badge,.observer-toolbar,.observer button { font-size:11px; }
.layer code,.layer-number,.architecture-caption,.crypto-examples .panel-header { font-size:11px; }
@media(max-width:760px) {
  .eyebrow,.section-label { font-size:11px; }
  .wordmark { font-size:12px; }
  .wordmark small { font-size:9px; }
  .header nav { font-size:15px; }
  .hero-role,.hero-intro,.supporting-statement>p:last-child,.section-description { font-size:15px; }
  .location,.hero-portrait .muted { font-size:12px; }
  .button,.text-link { font-size:13px; }
  .tech-strip .mono { font-size:11px; }
  .tech { font-size:13px; }
  .visual-top,.footer-bottom { font-size:11px; }
  .footer-top p,.footer nav { font-size:13px; }
}
/* About section: stronger hierarchy, comfortable reading size, and restrained accent highlights. */
.about-copy { max-width:780px; font-size:17px; line-height:1.95; color:#c4cdc2; }
.about-copy p { margin:0 0 22px; }
.about-copy .about-lead { max-width:760px; margin:0 0 30px; color:var(--text); font-size:clamp(22px,2.35vw,30px); line-height:1.55; letter-spacing:-.035em; }
.about-highlight { color:var(--green); font-weight:650; text-decoration:underline; text-decoration-color:rgba(187,217,162,.28); text-decoration-thickness:1px; text-underline-offset:4px; }
.about-highlight-warm { color:var(--rust); font-weight:650; }
@media(max-width:760px) {
  .about-copy { font-size:16px; line-height:1.9; }
  .about-copy p { margin-bottom:19px; }
  .about-copy .about-lead { font-size:clamp(20px,6vw,25px); line-height:1.55; margin-bottom:24px; }
}
"#);
    // A content version prevents browsers reusing CSS from an older deployment.
    let mut version = std::collections::hash_map::DefaultHasher::new();
    stylesheet.hash(&mut version);
    println!(
        "cargo:rustc-env=PORTFOLIO_STYLE_VERSION={:016x}",
        version.finish()
    );
    std::fs::write(output_path, stylesheet)
}
