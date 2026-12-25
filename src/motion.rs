//! Browser-side motion integration powered by Katang tweens.
//!
//! Leptos owns the DOM. Katang owns deterministic animation sampling, while
//! the browser supplies requestAnimationFrame timestamps.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use katang_core::AnimationConfig;
use katang_easing::Ease;
use katang_tween::Tween;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Element, HtmlElement};

struct RevealItem {
    element: HtmlElement,
    opacity: Tween<f64>,
    offset: Tween<f64>,
    completed: bool,
}

/// Starts restrained entrance motion for elements marked `.katang-reveal`.
///
/// This function is called only after hydration. If reduced motion is enabled,
/// the browser lacks the required APIs, or there are no matching elements,
/// the server-rendered page remains fully visible and usable.
pub(crate) fn start() {
    let Some(window) = web_sys::window() else {
        return;
    };

    if window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
    {
        return;
    }

    let Some(document) = window.document() else {
        return;
    };
    let Ok(nodes) = document.query_selector_all(".katang-reveal") else {
        return;
    };

    let mut items = Vec::new();
    for index in 0..nodes.length() {
        let Some(node) = nodes.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        let Ok(element) = element.dyn_into::<HtmlElement>() else {
            continue;
        };

        let style = element.style();
        if style.set_property("opacity", "0").is_err()
            || style.set_property("transform", "translate3d(0, 18px, 0)").is_err()
        {
            continue;
        }

        items.push(RevealItem {
            element,
            opacity: Tween::new(0.0, 1.0, AnimationConfig::new(560.0))
                .with_ease(Ease::OutCubic),
            offset: Tween::new(18.0, 0.0, AnimationConfig::new(680.0))
                .with_ease(Ease::OutCubic),
            completed: false,
        });
    }

    if items.is_empty() {
        return;
    }

    let items = Rc::new(RefCell::new(items));
    let started = Rc::new(Cell::new(false));
    let callback: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> =
        Rc::new(RefCell::new(None));
    let callback_ref = Rc::clone(&callback);
    let frame_items = Rc::clone(&items);
    let frame_started = Rc::clone(&started);
    let frame_window = window.clone();

    *callback.borrow_mut() = Some(Closure::wrap(Box::new(move |timestamp_ms: f64| {
        if !frame_started.get() {
            frame_started.set(true);
            for item in frame_items.borrow_mut().iter_mut() {
                item.opacity.play(timestamp_ms);
                item.offset.play(timestamp_ms);
            }
        }

        let mut keep_animating = false;
        {
            let mut items = frame_items.borrow_mut();
            for item in items.iter_mut().filter(|item| !item.completed) {
                let Some(opacity) = item.opacity.tick(timestamp_ms) else {
                    keep_animating = true;
                    continue;
                };
                let Some(offset) = item.offset.tick(timestamp_ms) else {
                    keep_animating = true;
                    continue;
                };

                let style = item.element.style();
                let _ = style.set_property("opacity", &format!("{:.4}", opacity.value));
                let _ = style.set_property(
                    "transform",
                    &format!("translate3d(0, {:.2}px, 0)", offset.value),
                );

                item.completed = opacity.completed && offset.completed;
                keep_animating |= !item.completed;
                if item.completed {
                    let _ = style.remove_property("opacity");
                    let _ = style.remove_property("transform");
                }
            }
        }

        if keep_animating {
            if let Some(callback) = callback_ref.borrow().as_ref() {
                let _ = frame_window.request_animation_frame(
                    callback.as_ref().unchecked_ref(),
                );
            }
        } else {
            callback_ref.borrow_mut().take();
        }
    }) as Box<dyn FnMut(f64)>));

    let scheduled = callback
        .borrow()
        .as_ref()
        .is_some_and(|callback| {
            window
                .request_animation_frame(callback.as_ref().unchecked_ref())
                .is_ok()
        });

    if !scheduled {
        callback.borrow_mut().take();
        for item in items.borrow().iter() {
            let style = item.element.style();
            let _ = style.remove_property("opacity");
            let _ = style.remove_property("transform");
        }
    }
}
