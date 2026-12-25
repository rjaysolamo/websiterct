use crate::app::{ProjectCard, SectionHeading};
use crate::content::*;
use leptos::prelude::*;

#[component]
pub(crate) fn About() -> impl IntoView {
    view! {
        <section id="about" class="section about-section" aria-labelledby="about-title"><div class="container about-grid">
            <div><SectionHeading number="01" label="About" title="About Me" id="about-title"/>
                <blockquote>"Building secure systems for the onchain world."</blockquote>
                <p class="mono small muted">"SELF-TAUGHT. ALWAYS LEARNING."</p>
            </div>
            <div class="about-copy">
                <p class="large-copy about-lead">"I’m "<span class="about-highlight">"Racker Joy Jugalbot"</span>", a "<span class="about-highlight">"Web3 Engineer"</span>" and "<span class="about-highlight-warm">"Blockchain Developer"</span>" focused on building secure, reliable, and practical decentralized systems."</p>
                <p>"My work spans "<span class="about-highlight">"Rust"</span>", "<span class="about-highlight-warm">"Solidity"</span>", and blockchain application development, with experience across smart contracts, backend infrastructure, blockchain applications, and developer tooling. I enjoy working close to the "<span class="about-highlight">"protocol layer"</span>" — understanding how systems work underneath the abstractions and turning complex technical problems into clean, maintainable solutions."</p>
                <p>"I’m also deeply interested in "<span class="about-highlight">"cryptography and secure systems"</span>", particularly "<span class="about-highlight-warm">"zero-knowledge proofs"</span>", "<span class="about-highlight-warm">"MPC"</span>", digital signatures, hashing, key management, and cryptographic protocols."</p>
                <p>"I believe great blockchain software isn’t just about putting something onchain — it’s about building systems that are "<span class="about-highlight">"secure, verifiable, efficient"</span>", and built to last."</p>
                <p>"I came to software without a computer-related degree, learning through "<span class="about-highlight">"independent study"</span>", practical projects, documentation, experimentation, and "<span class="about-highlight-warm">"AI-assisted learning"</span>". Building and sharing knowledge remain at the heart of that journey."</p>
            </div>
        </div></section>
    }
}

#[component]
pub(crate) fn Projects() -> impl IntoView {
    view! {
        <section id="projects" class="section container" aria-labelledby="projects-title">
            <div class="section-top"><div><SectionHeading number="02" label="Personal Projects" title="My Projects" id="projects-title"/><p class="section-description">"Projects I own and build. Each card links to its source repository."</p></div><a class="text-link" href="https://github.com/rjaysolamo?tab=repositories">"All repositories ↗"</a></div>
            <div class="projects">{PROJECTS.iter().copied().enumerate().map(|(index, project)| view! { <ProjectCard project index/> }).collect_view()}</div>
        </section>
    }
}

#[component]
pub(crate) fn OpenSource() -> impl IntoView {
    view! {
        <section id="open-source" class="section container" aria-labelledby="open-source-title">
            <div class="section-top"><div><SectionHeading number="03" label="Open-Source Contributions" title="Work Beyond My Repositories" id="open-source-title"/><p class="section-description">"Selected contributions to projects maintained by other teams. These are separate from my personal projects."</p></div><a class="button secondary" href=GITHUB>"@rjaysolamo ↗"</a></div>
            <div class="repository-grid">{CONTRIBUTIONS.iter().map(|(project, description, status, url)| view! {
                <article class="repository"><div><h3><a href=*url>{*project}<span aria-hidden="true">" ↗"</span></a></h3><span class="repository-icon" aria-hidden="true">"{ }"</span></div><p>{*description}</p><span class="repo-language">{*status}</span></article>
            }).collect_view()}</div>
            
        </section>
    }
}

#[component]
pub(crate) fn ExperienceSection() -> impl IntoView {
    view! {
        <section id="experience" class="section experience-section" aria-labelledby="experience-title"><div class="container">
            <SectionHeading number="04" label="Experience" title="Experience & Community" id="experience-title"/>
            <p class="section-description">"Rust infrastructure, smart contracts, and building with the developer community. Role descriptions supplied by Rjay; only supplied dates are shown."</p>
            <div class="experience-list">{EXPERIENCE.iter().map(|experience| view! {
                <article class="experience-row"><div class="experience-date"><span class="kind">{experience.kind}</span><p>{experience.date}</p>{(!experience.location.is_empty()).then(|| view! { <p>{experience.location}</p> })}</div><div><h3>{experience.role}<span>" — "{experience.organization}</span></h3><p>{experience.description}</p></div></article>
            }).collect_view()}</div>
            <details class="community-details"><summary>"Earlier community & ecosystem participation"</summary><div class="community-grid">{COMMUNITIES.iter().map(|(name, role)| view! { <article><h3>{*name}</h3><p>{*role}</p></article> }).collect_view()}</div><p class="small muted">"Community and ecosystem contributions."</p></details>
        </div></section>
    }
}

#[component]
pub(crate) fn Contact() -> impl IntoView {
    view! {
        <section id="contact" class="section container contact-section" aria-labelledby="contact-title"><div>
            <SectionHeading number="05" label="Contact" title="Let’s Build Something Onchain." id="contact-title"/>
            <p class="large-copy">"Have a blockchain project, infrastructure problem, or technical idea worth exploring? Let’s talk."</p>
            <p>"I’m open to roles, collaborations, and interesting problems in blockchain, smart contracts, and backend systems. The fastest way to reach me is any channel below."</p>
            <a class="button primary" href=format!("mailto:{EMAIL}")>"Email Me ↗"</a>
        </div><address class="contact-channels"><span class="availability"><span class="live-dot" aria-hidden="true"></span>"Open to opportunities"</span><dl><div><dt>"EMAIL"</dt><dd><a href=format!("mailto:{EMAIL}")>{EMAIL}" ↗"</a></dd></div><div><dt>"GITHUB"</dt><dd><a href=GITHUB>"github.com/rjaysolamo ↗"</a></dd></div><div><dt>"LINKEDIN"</dt><dd><a href=LINKEDIN>"linkedin.com/in/rjaysolamo ↗"</a></dd></div><div><dt>"LOCATION"</dt><dd>"Davao City, Philippines"</dd></div></dl></address></section>
    }
}
