#![forbid(unsafe_code)]
//! Lightweight, renderer-independent desktop shell model for Dexface.

pub mod settings;
use dextk::{Color, Palette, Rect, Size, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance { Dark, Light, System }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelPosition { Top, Bottom, Left, Right }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellSettings {
    pub appearance: Appearance,
    pub accent: Color,
    pub panel_position: PanelPosition,
    pub panel_size: u16,
    pub show_seconds: bool,
    pub animations: bool,
    pub reduce_transparency: bool,
}
impl Default for ShellSettings {
    fn default() -> Self {
        Self { appearance: Appearance::Dark, accent: Color::rgb(238,238,238),
            panel_position: PanelPosition::Bottom, panel_size: 44,
            show_seconds: false, animations: false, reduce_transparency: true }
    }
}
impl ShellSettings {
    pub fn theme(&self) -> Theme {
        let base = match self.appearance { Appearance::Light => Theme::light(), _ => Theme::dark() };
        base.with_accent(self.accent, if self.appearance == Appearance::Light { Color::WHITE } else { Color::BLACK })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppEntry { pub id:String, pub name:String, pub description:String, pub command:String, pub pinned:bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window { pub id:u64, pub title:String, pub app_id:String, pub bounds:Rect, pub workspace:u8, pub focused:bool, pub minimized:bool, pub maximized:bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace { pub index:u8, pub name:String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellLayout { pub screen:Size, pub panel:Rect, pub work_area:Rect }

impl ShellLayout {
    pub fn calculate(screen:Size, settings:&ShellSettings)->Self {
        let (w,h)=(screen.width,screen.height);
        let requested=u32::from(settings.panel_size);
        let (panel,work_area)=match settings.panel_position {
            PanelPosition::Top => {
                let t=requested.min(h);
                (Rect::new(0,0,w,t),Rect::new(0,t as i32,w,h.saturating_sub(t)))
            }
            PanelPosition::Bottom => {
                let t=requested.min(h);
                (Rect::new(0,h.saturating_sub(t) as i32,w,t),Rect::new(0,0,w,h.saturating_sub(t)))
            }
            PanelPosition::Left => {
                let t=requested.min(w);
                (Rect::new(0,0,t,h),Rect::new(t as i32,0,w.saturating_sub(t),h))
            }
            PanelPosition::Right => {
                let t=requested.min(w);
                (Rect::new(w.saturating_sub(t) as i32,0,t,h),Rect::new(0,0,w.saturating_sub(t),h))
            }
        };
        Self { screen, panel, work_area }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellEvent {
    OpenLauncher, CloseLauncher, SearchChanged(String), Launch(String),
    FocusWindow(u64), MinimizeWindow(u64), ToggleMaximize(u64),
    SwitchWorkspace(u8), OpenSettings, CloseSettings, SettingsChanged(ShellSettings),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellEffect { LaunchApplication(String), FocusWindow(u64), MinimizeWindow(u64), MaximizeWindow(u64), PersistSettings(ShellSettings) }

#[derive(Clone, Debug)]
pub struct DexShell {
    pub settings:ShellSettings, pub apps:Vec<AppEntry>, pub windows:Vec<Window>,
    pub workspaces:Vec<Workspace>, pub active_workspace:u8,
    pub launcher_open:bool, pub settings_open:bool, pub search:String,
}
impl Default for DexShell {
    fn default()->Self {
        Self { settings:ShellSettings::default(), apps:Vec::new(), windows:Vec::new(),
            workspaces:(1..=4).map(|index|Workspace{index,name:format!("Workspace {index}")}).collect(),
            active_workspace:1, launcher_open:false, settings_open:false, search:String::new() }
    }
}
impl DexShell {
    pub fn layout(&self,screen:Size)->ShellLayout { ShellLayout::calculate(screen,&self.settings) }
    pub fn visible_apps(&self)->impl Iterator<Item=&AppEntry> {
        let q=self.search.trim().to_lowercase();
        self.apps.iter().filter(move |a| q.is_empty() || a.name.to_lowercase().contains(&q)
            || a.description.to_lowercase().contains(&q) || a.id.to_lowercase().contains(&q))
    }
    pub fn dispatch(&mut self,event:ShellEvent)->Option<ShellEffect> {
        match event {
            ShellEvent::OpenLauncher=>{self.launcher_open=true;self.settings_open=false;None}
            ShellEvent::CloseLauncher=>{self.launcher_open=false;self.search.clear();None}
            ShellEvent::OpenSettings=>{self.settings_open=true;self.launcher_open=false;None}
            ShellEvent::CloseSettings=>{self.settings_open=false;None}
            ShellEvent::SearchChanged(v)=>{self.search=v;None}
            ShellEvent::Launch(id)=>Some(ShellEffect::LaunchApplication(id)),
            ShellEvent::FocusWindow(id)=>{for w in &mut self.windows{w.focused=w.id==id;}Some(ShellEffect::FocusWindow(id))}
            ShellEvent::MinimizeWindow(id)=>{if let Some(w)=self.windows.iter_mut().find(|w|w.id==id){w.minimized=true;w.focused=false;}Some(ShellEffect::MinimizeWindow(id))}
            ShellEvent::ToggleMaximize(id)=>{if let Some(w)=self.windows.iter_mut().find(|w|w.id==id){w.maximized=!w.maximized;}Some(ShellEffect::MaximizeWindow(id))}
            ShellEvent::SwitchWorkspace(i)=>{if self.workspaces.iter().any(|w|w.index==i){self.active_workspace=i;}None}
            ShellEvent::SettingsChanged(s)=>{self.settings=s.clone();Some(ShellEffect::PersistSettings(s))}
        }
    }
    /// Build a minimal monochrome desktop frame for any renderer backend.
    /// Text shaping and rasterization remain the responsibility of the backend.
    pub fn render_frame(&self, screen: Size) -> dextk::Frame {
        use dextk::{Frame, Point};
        let layout = self.layout(screen);
        let palette = self.palette();
        let mut frame = Frame::new(screen);
        frame.fill(Rect::new(0, 0, screen.width, screen.height), palette.background, 0);
        frame.fill(layout.panel, palette.surface, 0);

        let horizontal = matches!(self.settings.panel_position, PanelPosition::Top | PanelPosition::Bottom);
        if horizontal {
            let center_y = layout.panel.origin.y.saturating_add((layout.panel.size.height / 2) as i32);
            frame.text(Point { x: 16, y: center_y.saturating_add(5) }, "DEX", palette.text, 13);
            frame.text(Point { x: 76, y: center_y.saturating_add(5) }, "Workspace", palette.muted_text, 12);
            let right_label = if self.settings.show_seconds { "12:00:00" } else { "12:00" };
            let right_x = screen.width.saturating_sub(84).min(i32::MAX as u32) as i32;
            frame.text(Point { x: right_x, y: center_y.saturating_add(5) }, right_label, palette.text, 12);
            let divider_x = screen.width.saturating_sub(104).min(i32::MAX as u32) as i32;
            frame.commands.push(dextk::PaintCommand::Line {
                from: Point { x: divider_x, y: layout.panel.origin.y.saturating_add(9) },
                to: Point { x: divider_x, y: layout.panel.origin.y.saturating_add(layout.panel.size.height.saturating_sub(9) as i32) },
                color: palette.border, width: 1,
            });
        } else {
            let center_x = layout.panel.origin.x.saturating_add((layout.panel.size.width / 2) as i32);
            frame.text(Point { x: center_x.saturating_sub(10), y: 28 }, "D", palette.text, 14);
            for (index, workspace) in self.workspaces.iter().enumerate() {
                let y = 72_i32.saturating_add((index as i32).saturating_mul(28));
                let color = if workspace.index == self.active_workspace { palette.text } else { palette.muted_text };
                frame.fill(Rect::new(center_x.saturating_sub(3), y, 6, 6), color, 3);
            }
        }

        if self.settings_open {
            let width = screen.width.min(560);
            let height = screen.height.min(480);
            let x = screen.width.saturating_sub(width) / 2;
            let y = screen.height.saturating_sub(height) / 2;
            let panel = Rect::new(x as i32, y as i32, width, height);
            frame.fill(panel, palette.surface, 12);
            frame.stroke(panel, palette.border, 1, 12);
            frame.text(
                Point { x: panel.origin.x.saturating_add(24), y: panel.origin.y.saturating_add(38) },
                "DEXFACE SETTINGS",
                palette.text,
                16,
            );
            frame.text(
                Point { x: panel.origin.x.saturating_add(24), y: panel.origin.y.saturating_add(62) },
                "PERSONALIZE YOUR DESKTOP",
                palette.muted_text,
                10,
            );

            let appearance = match self.settings.appearance {
                Appearance::Dark => "DARK",
                Appearance::Light => "LIGHT",
                Appearance::System => "SYSTEM",
            };
            let position = match self.settings.panel_position {
                PanelPosition::Top => "TOP",
                PanelPosition::Bottom => "BOTTOM",
                PanelPosition::Left => "LEFT",
                PanelPosition::Right => "RIGHT",
            };
            let accent = format!("#{:02X}{:02X}{:02X}", self.settings.accent.red, self.settings.accent.green, self.settings.accent.blue);
            let rows = [
                ("Appearance", appearance.to_owned()),
                ("Accent colour", accent),
                ("Panel position", position.to_owned()),
                ("Panel size", format!("{} PX", self.settings.panel_size)),
                ("Show seconds", if self.settings.show_seconds { "ON" } else { "OFF" }.to_owned()),
                ("Animations", if self.settings.animations { "ON" } else { "OFF" }.to_owned()),
                ("Reduce transparency", if self.settings.reduce_transparency { "ON" } else { "OFF" }.to_owned()),
            ];
            for (index, (label, value)) in rows.iter().enumerate() {
                let row_y = panel.origin.y.saturating_add(104).saturating_add((index as i32).saturating_mul(44));
                frame.text(Point { x: panel.origin.x.saturating_add(24), y: row_y }, *label, palette.text, 13);
                frame.text(Point { x: panel.origin.x.saturating_add(width as i32).saturating_sub(150), y: row_y }, value.clone(), palette.muted_text, 12);
                frame.commands.push(dextk::PaintCommand::Line {
                    from: Point { x: panel.origin.x.saturating_add(24), y: row_y.saturating_add(12) },
                    to: Point { x: panel.origin.x.saturating_add(width as i32).saturating_sub(24), y: row_y.saturating_add(12) },
                    color: palette.border,
                    width: 1,
                });
            }
        } else if self.launcher_open {
            let width = screen.width.min(440);
            let height = screen.height.min(520);
            let x = screen.width.saturating_sub(width) / 2;
            let y = screen.height.saturating_sub(height) / 2;
            let panel = Rect::new(x as i32, y as i32, width, height);
            frame.fill(panel, palette.surface, 12);
            frame.stroke(panel, palette.border, 1, 12);
            frame.text(Point { x: panel.origin.x.saturating_add(24), y: panel.origin.y.saturating_add(38) },
                if self.search.is_empty() { "Search applications" } else { &self.search },
                palette.text, 16);
            for (index, app) in self.visible_apps().take(8).enumerate() {
                let row_y = panel.origin.y.saturating_add(82).saturating_add((index as i32).saturating_mul(42));
                frame.text(Point { x: panel.origin.x.saturating_add(24), y: row_y }, app.name.clone(), palette.text, 14);
                frame.text(Point { x: panel.origin.x.saturating_add(24), y: row_y.saturating_add(16) },
                    app.description.clone(), palette.muted_text, 11);
            }
        }
        frame
    }

    pub fn palette(&self)->Palette { self.settings.theme().palette }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn launcher_frame_contains_surface_and_app_labels() {
        let mut shell = DexShell::default();
        shell.apps.push(AppEntry { id:"files".into(), name:"Files".into(), description:"Browse files".into(), command:"dex-files".into(), pinned:true });
        shell.dispatch(ShellEvent::OpenLauncher);
        let frame = shell.render_frame(Size { width: 1280, height: 720 });
        assert!(frame.commands.iter().any(|command| matches!(command, dextk::PaintCommand::Text { value, .. } if value == "Files")));
        assert!(frame.commands.iter().any(|command| matches!(command, dextk::PaintCommand::StrokeRect { .. })));
    }

    #[test]
    fn settings_frame_shows_current_preferences() {
        let mut shell = DexShell::default();
        shell.dispatch(ShellEvent::OpenSettings);
        let frame = shell.render_frame(Size { width: 1280, height: 720 });
        assert!(frame.commands.iter().any(|command| matches!(command, dextk::PaintCommand::Text { value, .. } if value == "DEXFACE SETTINGS")));
        assert!(frame.commands.iter().any(|command| matches!(command, dextk::PaintCommand::Text { value, .. } if value == "BOTTOM")));
    }

    #[test]
    fn opening_launcher_closes_settings() {
        let mut shell = DexShell::default();
        shell.dispatch(ShellEvent::OpenSettings);
        shell.dispatch(ShellEvent::OpenLauncher);
        assert!(!shell.settings_open);
        assert!(shell.launcher_open);
    }

    #[test] fn oversized_panel_is_clamped_to_screen() {
        let settings = ShellSettings { panel_size: 900, panel_position: PanelPosition::Top, ..ShellSettings::default() };
        let layout = ShellLayout::calculate(Size { width: 800, height: 600 }, &settings);
        assert_eq!(layout.panel.size.height, 600);
        assert_eq!(layout.work_area.size.height, 0);
    }

    #[test] fn bottom_panel_reserves_work_area(){
        let s=DexShell::default();let l=s.layout(Size{width:1920,height:1080});
        assert_eq!(l.panel,Rect::new(0,1036,1920,44));assert_eq!(l.work_area,Rect::new(0,0,1920,1036));
    }
    #[test] fn panel_can_be_repositioned(){
        let s=ShellSettings{panel_position:PanelPosition::Left,..ShellSettings::default()};
        let l=ShellLayout::calculate(Size{width:1280,height:720},&s);
        assert_eq!(l.panel,Rect::new(0,0,44,720));assert_eq!(l.work_area,Rect::new(44,0,1236,720));
    }
    #[test] fn launcher_search_filters_apps(){
        let mut s=DexShell::default();
        s.apps=vec![
            AppEntry{id:"org.dexface.files".into(),name:"Files".into(),description:"Browse folders".into(),command:"dex-files".into(),pinned:true},
            AppEntry{id:"org.dexface.terminal".into(),name:"Terminal".into(),description:"Command line".into(),command:"dex-terminal".into(),pinned:false}];
        s.dispatch(ShellEvent::SearchChanged("file".into()));
        assert_eq!(s.visible_apps().count(),1);assert_eq!(s.visible_apps().next().unwrap().name,"Files");
    }
    #[test] fn invalid_workspace_is_ignored(){
        let mut s=DexShell::default();s.dispatch(ShellEvent::SwitchWorkspace(3));s.dispatch(ShellEvent::SwitchWorkspace(9));
        assert_eq!(s.active_workspace,3);
    }
}
