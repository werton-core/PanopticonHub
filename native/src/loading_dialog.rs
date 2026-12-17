use super::{video::EngineObject, Interface};
use std::{
    cell::{Cell, RefCell},
    ffi::{c_char, c_int, c_void, CStr},
};

type Panel = usize; // vgui::VPANEL (uintp)
type GetPanel = unsafe extern "system" fn(Interface, c_int) -> Panel;
type ChildCount = unsafe extern "system" fn(Interface, Panel) -> c_int;
type GetChild = unsafe extern "system" fn(Interface, Panel, c_int) -> Panel;
type GetName = unsafe extern "system" fn(Interface, Panel) -> *const c_char;
type IsVisible = unsafe extern "system" fn(Interface, Panel) -> bool;
type SetPos = unsafe extern "system" fn(Interface, Panel, c_int, c_int);
type GetPair = unsafe extern "system" fn(Interface, Panel, *mut c_int, *mut c_int);

// Windows x64 layouts of Valve's IEngineVGui and IPanel, including the destructor.
const GAME_UI: c_int = 1; // PANEL_GAMEUIDLL
const GET_PANEL: usize = 1;
const SET_POS: usize = 2;
const GET_POS: usize = 3;
const GET_SIZE: usize = 5;
const IS_VISIBLE: usize = 15;
const GET_CHILD_COUNT: usize = 17;
const GET_CHILD: usize = 18;
const GET_NAME: usize = 36;

struct GameUi {
    engine: EngineObject,
    panels: EngineObject,
    get_panel: GetPanel,
    child_count: ChildCount,
    get_child: GetChild,
    get_name: GetName,
    is_visible: IsVisible,
    set_pos: SetPos,
    get_pos: GetPair,
    get_size: GetPair,
    placement: Cell<Option<Placement>>,
}

// Храним координаты, но никогда не обращаемся к VGUI по сохранённому адресу.
// Движок может заменить панель или сам восстановить её расположение.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    id: Panel,
    original: c_int,
    hidden: c_int,
}

fn placement(
    previous: Option<Placement>,
    id: Panel,
    x: c_int,
    width: c_int,
    hide: bool,
) -> (Option<Placement>, c_int) {
    let original = previous
        .filter(|old| old.id == id && old.hidden == x)
        .map_or(x, |old| old.original);
    if !hide || !(1..=32766).contains(&width) {
        return (None, original);
    }
    let hidden = -width - 1;
    (
        Some(Placement {
            id,
            original,
            hidden,
        }),
        hidden,
    )
}

impl GameUi {
    fn load() -> Option<Self> {
        let engine = EngineObject::get("engine.dll", c"VEngineVGui001")?;
        let panels = EngineObject::get("vgui2.dll", c"VGUI_Panel009")?;
        // method проверяет адрес в модуле. Сигнатуры соответствуют указанным выше слотам этих версий VGUI.
        Some(Self {
            get_panel: unsafe {
                std::mem::transmute::<*const c_void, GetPanel>(engine.method(GET_PANEL)?)
            },
            child_count: unsafe {
                std::mem::transmute::<*const c_void, ChildCount>(panels.method(GET_CHILD_COUNT)?)
            },
            get_child: unsafe {
                std::mem::transmute::<*const c_void, GetChild>(panels.method(GET_CHILD)?)
            },
            get_name: unsafe {
                std::mem::transmute::<*const c_void, GetName>(panels.method(GET_NAME)?)
            },
            is_visible: unsafe {
                std::mem::transmute::<*const c_void, IsVisible>(panels.method(IS_VISIBLE)?)
            },
            set_pos: unsafe {
                std::mem::transmute::<*const c_void, SetPos>(panels.method(SET_POS)?)
            },
            get_pos: unsafe {
                std::mem::transmute::<*const c_void, GetPair>(panels.method(GET_POS)?)
            },
            get_size: unsafe {
                std::mem::transmute::<*const c_void, GetPair>(panels.method(GET_SIZE)?)
            },
            placement: Cell::new(None),
            engine,
            panels,
        })
    }

    fn named(&self, panel: Panel, name: &CStr) -> bool {
        let actual = unsafe { (self.get_name)(self.panels.interface, panel) };
        !actual.is_null()
            && unsafe { CStr::from_ptr(actual) }
                .to_bytes()
                .eq_ignore_ascii_case(name.to_bytes())
    }

    fn children(&self, panel: Panel) -> impl Iterator<Item = Panel> + '_ {
        let count = unsafe { (self.child_count)(self.panels.interface, panel) };
        (0..count.clamp(0, 512))
            .map(move |index| unsafe { (self.get_child)(self.panels.interface, panel, index) })
            .filter(|&child| child != 0)
    }

    fn visible(&self, panel: Panel) -> bool {
        unsafe { (self.is_visible)(self.panels.interface, panel) }
    }

    fn is_progress_dialog(&self, panel: Panel) -> bool {
        let mut progress = false;
        let mut cancel = false;
        for child in self.children(panel) {
            // The same frame name is used by the disconnect dialog.
            if self.named(child, c"CopyButton") && self.visible(child) {
                return false;
            }
            progress |= self.named(child, c"Progress") && self.visible(child);
            cancel |= self.named(child, c"CancelButton");
        }
        progress && cancel
    }

    fn position_dialog(&self, panel: Panel, hide: bool) -> bool {
        // SetVisible(false) оставляет GetLoadStatus() на последнем этапе прошлого входа.
        // Исключаем из области отрисовки только строку прогресса, сохраняя её обновления.
        let (mut x, mut y, mut width, mut height) = (0, 0, 0, 0);
        unsafe {
            (self.get_pos)(self.panels.interface, panel, &mut x, &mut y);
            (self.get_size)(self.panels.interface, panel, &mut width, &mut height);
        }
        let (next, target) = placement(self.placement.get(), panel, x, width, hide);
        self.placement.set(next);
        if target != x {
            unsafe { (self.set_pos)(self.panels.interface, panel, target, y) };
        }
        next.is_some()
    }

    fn update_dialog(&self, panel: Panel, depth: u8, hide: bool) -> bool {
        for child in self.children(panel) {
            if hide && !self.visible(child) {
                continue;
            }
            if self.named(child, c"LoadingDialog") {
                if hide && self.is_progress_dialog(child) {
                    return self.position_dialog(child, true);
                }
                if self.placement.get().is_some_and(|p| p.id == child) {
                    self.position_dialog(child, false);
                }
            } else if depth != 0 && self.update_dialog(child, depth - 1, hide) {
                return true;
            }
        }
        false
    }

    fn update(&self, hide: bool) -> bool {
        let root = unsafe { (self.get_panel)(self.engine.interface, GAME_UI) };
        let hidden = root != 0 && self.update_dialog(root, 2, hide);
        if !hide {
            self.placement.set(None);
        }
        hidden
    }
}

thread_local! {
    static GAME_UI_API: RefCell<Option<GameUi>> = const { RefCell::new(None) };
}

pub(super) fn update(hide: bool) -> bool {
    GAME_UI_API.with(|api| {
        let Ok(mut api) = api.try_borrow_mut() else {
            return false;
        };
        if hide && api.is_none() {
            *api = GameUi::load();
        }
        api.as_ref().is_some_and(|ui| ui.update(hide))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_dialog_keeps_its_position_across_frames_and_restores_on_error() {
        let (first, x) = placement(None, 1, 960, 400, true);
        assert!(x + 400 < 0);
        assert_eq!(placement(first, 1, x, 400, true), (first, x));
        let (wide, shifted) = placement(first, 1, x, 480, true);
        assert!(shifted + 480 < 0);
        assert_eq!(placement(wide, 1, shifted, 480, false), (None, 960));
    }

    #[test]
    fn replacement_and_engine_layout_take_precedence_over_saved_position() {
        let (first, x) = placement(None, 1, 960, 400, true);
        assert_eq!(placement(first, 1, 420, 400, false), (None, 420));
        assert_eq!(placement(first, 2, 350, 400, false), (None, 350));
        let (moved, _) = placement(first, 1, 800, 400, true);
        assert_eq!(placement(moved, 1, x, 400, false), (None, 800));
        for width in [0, -1, i32::MAX] {
            assert_eq!(placement(None, 1, 320, width, true), (None, 320));
        }
    }
}
