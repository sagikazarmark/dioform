use std::{cell::RefCell, rc::Rc};

use dioform::{
    FieldUpdateOrigin, Form, FormHandle, ParsedTextBinding, SubmitBlocker,
    use_form_listener_for_origin, use_number,
};
use dioxus::prelude::{Element, VNode, VirtualDom};

#[derive(Clone, Default, PartialEq, Form)]
struct Point {
    x: f64,
    y: f64,
}

#[test]
fn each_key_appends_to_the_rendered_text_and_updates_the_draft() {
    let form = FormHandle::new(Point::default());
    let x = form.number(Point::fields().x()).format_on_focus_exit();
    for sign in ["", "-"] {
        x.on_input(format!("{sign}1"));
        for suffix in [".", "0", "5"] {
            x.on_input(x.value() + suffix);
            assert!(form.can_submit());
            assert_eq!(form.snapshot().x, x.value().parse::<f64>().unwrap());
        }
        assert_eq!(x.value(), format!("{sign}1.05"));
        assert_eq!(
            form.snapshot().x,
            if sign.is_empty() { 1.05 } else { -1.05 }
        );
    }

    x.on_input("1.0");
    x.on_commit();
    assert_eq!(x.value(), "1.0");
    assert_eq!(form.snapshot().x, 1.0);
    x.on_focus_exit();
    assert_eq!(x.value(), "1");

    x.on_input("2.");
    x.on_input("-");
    x.on_commit();
    x.on_focus_exit();
    assert_eq!(x.value(), "-");
    assert_eq!(form.snapshot().x, 2.0);
    assert!(
        form.submit_availability()
            .contains(SubmitBlocker::ParseErrors)
    );
    x.on_input("-2.0");
    assert!(form.can_submit());
    assert_eq!(x.value(), "-2.0");
}

#[test]
fn spelling_belongs_to_one_mount_and_one_write_even_when_values_are_equal() {
    #[derive(Clone, Default, PartialEq, Form)]
    struct Plot {
        point: Point,
    }
    let form = FormHandle::new(Plot::default());
    let point = Plot::fields().point();
    let path = point.clone().join(Point::fields().x());
    let x = form.number(path.clone()).format_on_focus_exit();
    let other = form.number(path.clone());

    x.on_input("0.");
    form.set_field(point.clone().join(Point::fields().y()), 1.0);
    assert_eq!(x.value(), "0.");
    assert_eq!(other.value(), "0");
    other.on_input("0.00");
    assert_eq!(other.value(), "0");
    assert_eq!(x.value(), "0");

    x.on_input("0.");
    form.set_field(path.clone(), 0.0);
    assert_eq!(x.value(), "0");
    x.on_input("0.");
    form.set_field(point, Point::default());
    assert_eq!(x.value(), "0");
    x.on_input("0.");
    form.reset_field(path);
    assert_eq!(x.value(), "0");
    x.on_input("0.");
    form.reset();
    assert_eq!(x.value(), "0");
    x.on_input("0.");
    form.reinitialize(Plot::default());
    assert_eq!(x.value(), "0");
}

#[test]
fn collection_edits_follow_the_item_but_end_on_replacement() {
    #[derive(Clone, Form)]
    struct Plot {
        points: Vec<Point>,
    }
    let form = FormHandle::new(Plot {
        points: vec![Point::default(); 2],
    });
    let points = form.collection(Plot::fields().points());
    let item = &points.items()[0];
    let x = item.number(Point::fields().x()).format_on_focus_exit();
    x.on_input("1.0");
    assert!(points.move_to_index(item.identity(), 1));
    assert_eq!(x.value(), "1.0");
    assert_eq!(form.snapshot().points[1].x, 1.0);
    x.on_focus_exit();
    assert_eq!(x.value(), "1");
    x.on_input("2.");
    item.number(Point::fields().x()).set_value(3.0);
    assert_eq!(x.value(), "3");
}

struct Probe {
    form: FormHandle<Point>,
    binding: RefCell<Option<ParsedTextBinding<Point, f64>>>,
    rendered: RefCell<String>,
}

impl Probe {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            form: FormHandle::new(Point::default()),
            binding: RefCell::default(),
            rendered: RefCell::default(),
        })
    }
}

#[test]
fn value_only_reader_reacts_to_focus_exit_and_retained_clone_forgets_unmounted_edit() {
    fn render(probe: Rc<Probe>) -> Element {
        let x = use_number(&probe.form, Point::fields().x()).format_on_focus_exit();
        use_form_listener_for_origin(probe.form.clone(), FieldUpdateOrigin::User, |ctx| {
            if ctx.form().snapshot().x > 10.0 {
                ctx.form().set_field(Point::fields().x(), 10.0);
            }
        });
        probe.rendered.replace(x.value());
        probe.binding.replace(Some(x));
        VNode::empty()
    }
    let probe = Probe::new();
    let mut dom = VirtualDom::new_with_props(render, probe.clone());
    dom.rebuild_in_place();
    let x = probe.binding.borrow().clone().unwrap();
    x.on_input("1.");
    dom.render_immediate_to_vec();
    assert_eq!(*probe.rendered.borrow(), "1.");
    x.on_input("1.0");
    dom.render_immediate_to_vec();
    assert_eq!(*probe.rendered.borrow(), "1.0");
    x.on_focus_exit();
    dom.render_immediate_to_vec();
    assert_eq!(*probe.rendered.borrow(), "1");
    x.on_input("11.0");
    assert_eq!(x.value(), "10", "listener replacement must win");
    x.on_input("3.");
    drop(dom);
    assert_eq!(x.value(), "3");
}

#[cfg(feature = "dioxus-field")]
#[test]
fn convention_distinguishes_user_edits_from_programmatic_text() {
    use dioxus_field::{Binding, ChangeOrigin};

    #[derive(Default)]
    struct Widget {
        binding: RefCell<Option<Binding<String>>>,
        rendered: RefCell<String>,
    }
    fn render(widget: Rc<Widget>) -> Element {
        let form = dioform::use_form(Point::default());
        let x = use_number(&form, Point::fields().x()).format_on_focus_exit();
        let binding: Binding<String> = x.into();
        widget.rendered.replace((binding.read)());
        widget.binding.replace(Some(binding));
        VNode::empty()
    }
    let widget = Rc::new(Widget::default());
    let mut dom = VirtualDom::new_with_props(render, widget.clone());
    dom.rebuild_in_place();
    let binding = widget.binding.borrow().clone().unwrap();
    binding.write("1.0".into(), ChangeOrigin::User);
    binding.commit();
    dom.render_immediate_to_vec();
    assert_eq!(*widget.rendered.borrow(), "1.0");
    binding.focus_exit();
    dom.render_immediate_to_vec();
    assert_eq!(*widget.rendered.borrow(), "1");
    binding.write("2.".into(), ChangeOrigin::User);
    binding.write("2.00".into(), ChangeOrigin::Programmatic);
    dom.render_immediate_to_vec();
    assert_eq!(*widget.rendered.borrow(), "2");
}
