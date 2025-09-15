// Required imports for GTK and libadwaita functionality
use adw::subclass::prelude::*;
use gtk::glib::{self, Object};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use libadwaita as adw;

// This macro creates a Rust wrapper type around our window implementation.
// It defines how our custom window type relates to GTK's widget hierarchy.
glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        // List of parent classes our window inherits from
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        // List of interfaces our window implements
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

// Public interface for our Window type
impl Window {
    pub fn new(app: &adw::Application) -> Self {
        // Create a new window instance and associate it with the application
        Object::builder().property("application", app).build()
    }
}

// Private implementation details of our Window
mod imp {
    use super::*;
    use gtk::CompositeTemplate;

    // Define the structure of our window class
    #[derive(Default, CompositeTemplate)]
    // Specify the UI template file to use (created with Blueprint)
    #[template(resource = "/org/gtk_rust_libadwaita/ui/window.ui")]
    pub struct Window {
        // These fields correspond to widgets in our UI file that we want to interact with
        // The id values must match the widget IDs in the UI file
        #[template_child(id = "split_view")]
        pub split_view: TemplateChild<adw::OverlaySplitView>,

        #[template_child(id = "sidebar_toggle")]
        pub sidebar_toggle: TemplateChild<gtk::ToggleButton>,
    }

    // Implementation of the GObject subclass interface
    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        // This name must match the class name in the UI template
        const NAME: &'static str = "MainWindow";
        type Type = super::Window;
        type ParentType = adw::ApplicationWindow;

        // Called when the class is initialized
        fn class_init(klass: &mut Self::Class) {
            // Bind the template to the class
            klass.bind_template();
        }

        // Called for each instance of the window
        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            // Initialize the template for this instance
            obj.init_template();
        }
    }

    // Required trait implementations for GTK widgets
    impl ObjectImpl for Window {
        fn constructed(&self) {
            // Call parent class's construction handler
            self.parent_constructed();
        }
    }

    // Implement empty traits required for GTK widgets
    // These could be used to override default widget behavior if needed
    impl WidgetImpl for Window {}
    impl WindowImpl for Window {}
    impl ApplicationWindowImpl for Window {}
    impl AdwApplicationWindowImpl for Window {}
}

// Function to create and show the window
pub fn build_ui(app: &adw::Application) {
    // Create a new window instance
    let window = Window::new(app);
    // Show the window
    window.present();
}
