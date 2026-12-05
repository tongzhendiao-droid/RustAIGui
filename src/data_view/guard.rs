//! Stable widget identity and pointer-activated keyboard navigation.
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{Element, Event, Length, Rectangle, Size, Theme};

pub(super) struct Guard<'a, Message> {
    child: Element<'a, Message>,
    identity: (u64, usize, u32),
    navigate: Option<Box<dyn Fn(i8) -> Message + 'a>>,
    vertical_only: bool,
}
struct State {
    identity: (u64, usize, u32),
    focused: bool,
    shift: bool,
}
impl<'a, Message: 'a> Guard<'a, Message> {
    pub(super) fn new(
        child: Element<'a, Message>,
        identity: (u64, usize, u32),
        navigate: Option<Box<dyn Fn(i8) -> Message + 'a>>,
    ) -> Self {
        Self {
            child,
            identity,
            navigate,
            vertical_only: false,
        }
    }
    pub(super) fn vertical_only(mut self) -> Self {
        self.vertical_only = true;
        self
    }
    pub(super) fn into_element(self) -> Element<'a, Message> {
        Element::new(self)
    }
}
impl<Message> Widget<Message, Theme, iced::Renderer> for Guard<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State {
            identity: self.identity,
            focused: false,
            shift: false,
        })
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.child.as_widget())]
    }
    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.identity != self.identity {
            state.identity = self.identity;
            state.focused = false;
            tree.children = self.children();
        } else {
            tree.diff_children(std::slice::from_ref(&self.child));
        }
    }
    fn size(&self) -> Size<Length> {
        self.child.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.child
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.child.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) = event {
            tree.state.downcast_mut::<State>().shift = modifiers.shift();
        }
        if self.vertical_only {
            let horizontal = match event {
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x, y },
                }) => x.abs() > y.abs(),
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x, y },
                }) => tree.state.downcast_ref::<State>().shift || x.abs() > y.abs(),
                _ => false,
            };
            if horizontal {
                return;
            } // Leave horizontal gestures to the shared outer viewport.
        }
        if let Some(navigate) = &self.navigate {
            let state = tree.state.downcast_mut::<State>();
            if matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            ) {
                state.focused = cursor.position().is_some_and(|point| {
                    layout.bounds().contains(point) && viewport.contains(point)
                });
            }
            if matches!(event, Event::Window(iced::window::Event::Unfocused)) {
                state.focused = false;
            }
            if let Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            {
                if matches!(
                    key,
                    iced::keyboard::Key::Named(
                        iced::keyboard::key::Named::Tab | iced::keyboard::key::Named::Escape
                    )
                ) {
                    state.focused = false;
                }
                if state.focused && modifiers.is_empty() {
                    let direction = match key {
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowUp) => Some(-1),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowDown) => {
                            Some(1)
                        }
                        _ => None,
                    };
                    if let Some(direction) = direction {
                        shell.publish(navigate(direction));
                        shell.capture_event();
                        return;
                    }
                }
            }
        }
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }
}
