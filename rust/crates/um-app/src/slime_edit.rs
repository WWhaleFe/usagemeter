//! 상자 배치 편집(3.0): 설정 창 단추와 상자 위 끌기가 같은 길로 배치를 고친다.

use serde_json::{Value, json};
use tauri::AppHandle;
use um_core::slime::config::{Kind, Layouts, ViewSet};
use um_core::slime::edit::{self, Deny, Op};
use um_core::slime::layout::View;

use crate::state::AppState;

/// 되돌리기를 남기는 수.
const KEEP: usize = 40;

/// 편집 중인 상태. `hist`는 저장돼 있던 배치(None = 처음 배치)와 `v_same`.
pub struct SlimeEdit {
    pub kind: Kind,
    /// 고치는 보기. 간단히·자세히는 상자 위에서만 고치고, 설정 창에는 편집 중으로 알리지 않는다.
    pub view: View,
    pub sel: Option<usize>,
    hist: Vec<(Option<Layouts>, bool)>,
}

/// 지금 상자에 쓰는 배치.
pub fn current(st: &AppState) -> Layouts {
    let mut l = stored(st);
    if st.slime.v_same { l.v = edit::tall(&l.h); }
    l
}

/// 저장된 배치. 로그아웃한 AI의 고리는 뺀다.
fn stored(st: &AppState) -> Layouts {
    let ais = crate::slime_data::active_ids(st);
    let base = Layouts::base(&ais);
    match &st.slime.layouts {
        // 켠 직후라 사용량이 아직 없으면 저장된 배치를 그대로 둔다.
        Some(l) if ais.is_empty() => l.clone(),
        Some(l) => edit::only(l, &ais, &base),
        None => base,
    }
}

pub fn state(st: &AppState) -> Value {
    st.slime_edit.as_ref().filter(|e| e.view == View::Glance).map_or(Value::Null, |e| json!({ "kind": e.kind, "sel": e.sel, "undo": !e.hist.is_empty() }))
}

/// 배치를 바꾸고 되돌리기에 남긴다. 처음 배치와 같아지면 None으로 저장해 계정이 늘 때 따라가게 한다.
fn store(st: &mut AppState, new: Option<Layouts>, v_same: bool) {
    let new = new.filter(|l| *l != Layouts::base(&crate::slime_data::active_ids(st)));
    if new == st.slime.layouts && v_same == st.slime.v_same { return; }
    let old = (std::mem::replace(&mut st.slime.layouts, new), std::mem::replace(&mut st.slime.v_same, v_same));
    if let Some(e) = &mut st.slime_edit {
        if e.hist.len() == KEEP { e.hist.remove(0); }
        e.hist.push(old);
    }
    st.save();
}

/// `on_box`면 상자 위에서 한 일이다. 상자는 늘 최소 크기로 떠 있으므로 거기에 맞춰 계산한다.
fn apply(st: &mut AppState, kind: Kind, op: &Op, on_box: bool) -> Result<(), Deny> {
    let mut l = current(st);
    if on_box { l = edit::snug(l); }
    if on_box && matches!(op, Op::Place { .. }) { l = edit::roomy(l); }
    let sel = edit::apply(&mut l, kind, op, &Layouts::base(&crate::slime_data::active_ids(st)))?;
    if on_box { l = edit::snug(l); }
    // 세로를 직접 고치면 그때부터 따로 쓰고, 처음 배치로 돌리면 다시 가로를 따른다. 따르는 동안에는 저장된 세로를 건드리지 않는다.
    let same = if kind == Kind::V { matches!(op, Op::Base) } else { st.slime.v_same };
    if same { l.v = stored(st).v; }
    store(st, Some(l), same);
    if let Some(e) = st.slime_edit.as_mut().filter(|e| e.kind == kind) { e.sel = sel; }
    Ok(())
}

/// 상자 위에서 한 일. 메인 스레드에서 상자를 빌리지 않은 채로 부른다.
#[derive(Clone)]
pub enum Act {
    Select(usize),
    Op(Op),
    /// 간단히·자세히에서 AI를 `to`가 있던 자리(`sel`번째)로 옮긴다.
    Shift { ai: String, to: String, sel: usize },
    /// 간단히·자세히에서 AI를 뺀다.
    Hide(String),
}

/// 고치기를 시작하거나 끝낼 때 저장된 배치의 빈 줄을 접는다.
fn tidy(st: &mut AppState) {
    if let Some(l) = st.slime.layouts.take() {
        st.slime.layouts = Some(edit::snug(l));
        st.save();
    }
}

/// 뜬 상자를 꾹 눌러 고치기 시작.
pub fn begin(app: &AppHandle, kind: Kind, view: View, sel: usize) {
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        tidy(&mut st);
        st.slime_edit = Some(SlimeEdit { kind, view, sel: Some(sel), hist: vec![] });
    }
    crate::ipc::changed(app);
}

fn view_set(st: &mut AppState, view: View) -> &mut ViewSet {
    if view == View::Simple { &mut st.slime.simple_view } else { &mut st.slime.detail_view }
}

pub fn run(app: &AppHandle, a: Act) {
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        let Some(e) = &mut st.slime_edit else { return };
        let (kind, view) = (e.kind, e.view);
        match a {
            Act::Select(i) => e.sel = Some(i),
            Act::Op(op) => { let _ = apply(&mut st, kind, &op, true); }
            Act::Shift { ai, to, sel } => {
                e.sel = Some(sel);
                let ids = crate::slime_data::active_ids(&st);
                view_set(&mut st, view).shift(&ids, &ai, &to);
                st.save();
            }
            Act::Hide(ai) => {
                e.sel = None;
                let ids = crate::slime_data::active_ids(&st);
                view_set(&mut st, view).hide(&ids, &ai);
                st.save();
            }
        }
    }
    crate::ipc::changed(app);
}

pub fn end(app: &AppHandle) {
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        if st.slime_edit.take().is_none() { return; }
        tidy(&mut st);
    }
    crate::ipc::changed(app);
}

/// 설정 창의 `slimeEdit` 명령. 거절되면 `{deny}`를 돌려준다.
pub fn command(app: &AppHandle, arg: Value) -> Result<Value, String> {
    let mut out = Value::Null;
    {
        let st = crate::shared(app);
        let mut st = st.lock().unwrap();
        let cfg = st.slime.clone();
        let kind = || serde_json::from_value::<Kind>(arg["kind"].clone()).map(|k| cfg.board(k)).map_err(|e| e.to_string());
        match arg["cmd"].as_str().unwrap_or_default() {
            "start" => { tidy(&mut st); st.slime_edit = Some(SlimeEdit { kind: kind()?, view: View::Glance, sel: Some(0), hist: vec![] }); }
            "kind" => { let k = kind()?; if let Some(e) = &mut st.slime_edit { (e.kind, e.sel) = (k, Some(0)); } }
            "select" => {
                let i = arg["i"].as_u64().map(|i| i as usize);
                if let Some(e) = &mut st.slime_edit { e.sel = i; }
            }
            "undo" => if let Some(old) = st.slime_edit.as_mut().and_then(|e| { e.sel = None; e.hist.pop() }) {
                (st.slime.layouts, st.slime.v_same) = old;
                st.save();
            },
            "set" => {
                let l = serde_json::from_value(arg["layouts"].clone()).map_err(|e| e.to_string())?;
                let same = st.slime.v_same;
                store(&mut st, l, same);
                if let Some(e) = &mut st.slime_edit { e.sel = None; }
            }
            "op" => {
                let op: Op = serde_json::from_value(arg.clone()).map_err(|e| e.to_string())?;
                if let Err(d) = apply(&mut st, kind()?, &op, false) { out = json!({ "deny": format!("{d:?}").to_lowercase() }); }
            }
            "done" => { st.slime_edit = None; tidy(&mut st); }
            c => return Err(format!("slimeEdit {c}")),
        }
    }
    crate::ipc::changed(app);
    Ok(out)
}
