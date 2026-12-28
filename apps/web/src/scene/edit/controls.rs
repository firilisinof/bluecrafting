use std::collections::BTreeSet;

use extraction::tools::{Combine, MAX_LIMIT, Match, Targets};
use leptos::prelude::*;

use super::{
    Scene,
    tools::{Tool, coordinate},
};
use crate::Icon;

#[component]
pub(super) fn Toolbar(scene: Scene) -> impl IntoView {
    let e = scene.edits;
    let t = e.tools;
    let busy = move || e.busy.get() || t.working.get();
    let tool = move |tool: Tool, icon: &'static str, tip: &'static str| {
        view! {
            <button aria-pressed=move||(t.active.get()==Some(tool)).to_string()
                disabled=busy title=tip on:click=move|_|scene.choose(tool)>
                <Icon name=icon/>{tool.label()}
            </button>
        }
    };
    let mode = move |decision| {
        (t.active.get().is_some() && t.decision.get() == Some(decision)).to_string()
    };
    view! {
        <div class="view-tools edit-tools panel row" role="toolbar" aria-label="Edit selection"
            data-history-bytes=move||e.history.with(|h|h.bytes()) data-count=move||e.count.get()>
            {tool(Tool::Wand,"wand","Pick a wall, roof, floor or patch of ground")}
            {tool(Tool::Brush,"brush","Click or drag over visible blocks")}
            {tool(Tool::Box,"box","Pick two corners or drag between blocks")}
            <button class="group" aria-pressed=move||mode(true) disabled=busy on:click=move |_|scene.mode(Some(true))><Icon name="add"/>"Add"</button>
            <button aria-pressed=move||mode(false) disabled=busy on:click=move |_|scene.mode(Some(false))><Icon name="remove"/>"Remove"</button>
            <button class="group" disabled=move||busy()||t.pending()||!e.history.with(|h|h.can_undo()) on:click=move |_|scene.history(false)><Icon name="undo"/>"Undo"</button>
            <button disabled=move||busy()||t.pending()||!e.history.with(|h|h.can_redo()) on:click=move |_|scene.history(true)><Icon name="redo"/>"Redo"</button>
        </div>
        {move||t.active.get().map(|tool|view!{
            <div class="tool-choices" hidden=move||e.busy.get()>
                <button class="settings" aria-expanded=move||t.menu.get().to_string() aria-controls="tool-options"
                    disabled=move||t.working.get()
                    on:click=move|_|{scene.options.set(false);e.detection.menu.set(false);t.menu.update(|v|*v = !*v)}>
                    {tool.label()}" options"
                </button>
                <small class="filter-label" hidden=move||t.menu.get()||t.decision.get().is_some() && t.filter.with(String::is_empty)>
                    {move||{
                        let mut parts=vec![];
                        if t.decision.get().is_none(){parts.push("Clear override".to_string())}
                        if !t.filter.with(String::is_empty){parts.push(material(&t.filter.get()))}
                        crate::details(parts)
                    }}
                </small>
                {move||t.menu.get().then(||view!{<Options scene tool/>})}
            </div>
        })}
        <div class="target-panel panel row" hidden=move||t.first.get().is_none()||t.menu.get()>
            <span>{move||t.first.get().map(|p|format!("Pick the corner opposite {}",coordinate(p)))}</span>
            <button on:click=move|_|scene.discard_targets()>"Cancel"</button>
        </div>
        <div class="target-panel panel row" class:refining=move||t.active.get()==Some(Tool::Wand)
            hidden=move||t.preview.with(Option::is_none)||t.menu.get()>
            <div role="status">
                <span>{move||t.preview.with(|p|p.as_ref().map(|targets|{
                    let n=targets.count();
                    let action=match t.decision.get(){Some(true)=>"Add",Some(false)=>"Remove",None=>"Clear overrides on"};
                    format!("{action} {} {}",crate::scene::quantity(n.into()),if n==1{"block"}else{"blocks"})
                }))}</span>
                <small class="limit" hidden=move||!t.preview.with(|p|p.as_ref().is_some_and(Targets::truncated))>"Limit reached. More blocks match."</small>
            </div>
            <div class="row refinement" role="group" aria-label="Adjust preview" hidden=move||t.active.get()!=Some(Tool::Wand)>
                <button disabled=busy title="Include one ring of neighbors" on:click=move|_|scene.resize_preview(true)>"Grow"</button>
                <button disabled=busy title="Peel away the outer edge" on:click=move|_|scene.resize_preview(false)>"Shrink"</button>
                <PickMode scene operation=Combine::Add label="Add pick"/>
                <PickMode scene operation=Combine::Subtract label="Subtract pick"/>
            </div>
            <button disabled=busy on:click=move|_|scene.discard_targets()>"Cancel"</button>
            <button disabled=busy class="primary" on:click=move|_|scene.accept()>"Apply"</button>
        </div>
        <div role="alert" class="tool-error row" hidden=move||t.error.get().is_none()||t.menu.get()>
            <span>{move||t.error.get()}</span>
            <button on:click=move|_|t.error.set(None)>"Dismiss"</button>
        </div>
    }
}

#[component]
fn PickMode(scene: Scene, operation: Combine, label: &'static str) -> impl IntoView {
    let t = scene.edits.tools;
    let hint = match operation {
        Combine::Add => "Keep this preview and add each new pick",
        Combine::Subtract => "Take each new pick out of this preview",
    };
    view! {
        <button aria-pressed=move||(t.combine.get()==Some(operation)).to_string()
            disabled=move||t.working.get() title=hint on:click=move|_|{
                t.error.set(None);
                t.combine.update(|p| *p=(*p!=Some(operation)).then_some(operation));
            }>{label}</button>
    }
}

fn material(id: &str) -> String {
    id.trim_start_matches("minecraft:")
        .split('_')
        .map(|s| {
            let mut it = s.chars();
            it.next()
                .map(|c| format!("{}{}", c.to_ascii_uppercase(), it.as_str()))
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
fn Options(scene: Scene, tool: Tool) -> impl IntoView {
    let t = scene.edits.tools;
    let names = scene.project.with_value(|p| {
        p.volume
            .palette
            .iter()
            .filter(|s| !s.air())
            .map(|s| s.name.clone())
            .chain(
                p.volume
                    .decorations
                    .iter()
                    .filter(|d| !d.attached())
                    .map(|d| d.kind.clone()),
            )
            .collect::<BTreeSet<_>>()
    });
    view! {
        <div id="tool-options" class="panel">
            {(tool==Tool::Wand).then(||view!{<WandOptions scene/>})}
            <label>"Material filter"
                <select aria-label="Material filter" on:change=move|e|{
                    if tool == Tool::Wand { t.error.set(None); } else { scene.discard_targets(); }
                    t.filter.set(event_target_value(&e));
                }>
                    <option value="">"All materials"</option>
                    {names.into_iter().map(|id|{
                        let name=material(&id);
                        let selected=t.filter.with_untracked(|current|current==&id);
                        view!{<option value=id selected=selected>{name}</option>}
                    }).collect_view()}
                </select>
            </label>
            {(tool==Tool::Box).then(||view!{<BoxOptions scene/>})}
            {move||t.error.get().map(|error|view!{<span role="alert" class="limit">{error}</span>})}
            <button aria-pressed=move||t.decision.get().is_none().to_string() title="Return selected blocks to their suggestions"
                on:click=move|_|scene.mode(None)><Icon name="undo"/>"Clear override"</button>
        </div>
    }
}

#[component]
fn WandOptions(scene: Scene) -> impl IntoView {
    let t = scene.edits.tools;
    let directions = [
        ("−X", "West"),
        ("+X", "East"),
        ("−Y", "Down"),
        ("+Y", "Up"),
        ("−Z", "North"),
        ("+Z", "South"),
    ];
    let select = move |mode| t.wand.get_untracked().mode == mode;
    view! {
        <label>"Match"
            <select aria-label="Match" on:change=move|e|{
                t.error.set(None);
                t.wand.update(|w|w.mode=match event_target_value(&e).as_str(){
                    "block"=>Match::Block, "material"=>Match::Material,
                    "state"=>Match::State, "family"=>Match::Family, "solid"=>Match::Solid, _=>Match::Part
                });
            }>
                <option value="part" selected=select(Match::Part)>"Building part"</option>
                <option value="block" selected=select(Match::Block)>"One block"</option>
                <option value="material" selected=select(Match::Material)>"Same material"</option>
                <option value="state" selected=select(Match::State)>"Same state"</option>
                <option value="family" selected=select(Match::Family)>"Material family"</option>
                <option value="solid" selected=select(Match::Solid)>"Any solid block"</option>
            </select>
        </label>
        <div role="group" aria-label="Directions" class="directions">
            {directions.into_iter().enumerate().map(|(i,(label,title))|view!{
                <button title=title aria-pressed=move||t.wand.with(|w|w.directions[i]).to_string()
                    on:click=move|_|{
                        t.error.set(None);
                        t.wand.update(|w|w.directions[i] = !w.directions[i]);
                    }>{label}</button>
            }).collect_view()}
        </div>
        <label class="block-limit">"Block limit"
            <input aria-label="Block limit" type="number" min="1" max=MAX_LIMIT step="1"
                value=t.wand.get_untracked().limit on:input=move|e|{
                    t.error.set(None);
                    let limit=event_target_value(&e).parse().unwrap_or(0);
                    t.wand.update(|w|w.limit=limit);
                    if !(1..=MAX_LIMIT).contains(&limit){ t.error.set(Some("Use a block limit from 1 to 1,000,000.")); }
                }/>
        </label>
    }
}

#[component]
fn BoxOptions(scene: Scene) -> impl IntoView {
    let t = scene.edits.tools;
    view! {
        <form class="corners" on:submit=move |e|{e.prevent_default();scene.coordinates()}>
            {["From","To"].into_iter().zip(t.corners).map(|(label,text)|view!{
                <label>{label}" (X, Y, Z)"
                    <input type="text" aria-label=label prop:value=move||text.get() maxlength="48"
                        on:input=move|e|{scene.discard_targets();text.set(event_target_value(&e));}/>
                </label>
            }).collect_view()}
            <div class="row">
                <button type="button" on:click=move|_|{scene.discard_targets();scene.reset_corners()}>"Full range"</button>
                <button type="submit" class="primary">"Select box"</button>
            </div>
        </form>
    }
}
