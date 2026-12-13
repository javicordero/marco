// Test-only drag source for the private Sway compositor.
#include <gtk/gtk.h>
#include <gdk/gdkwayland.h>
#include "pointer.h"

// An empty Sway seat doesn't advertise pointer events until a device exists.
static struct zwlr_virtual_pointer_v1 *pointer;
static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version) {
    if (strcmp(interface, "zwlr_virtual_pointer_manager_v1") != 0)
        return;
    struct zwlr_virtual_pointer_manager_v1 *manager = wl_registry_bind(
        registry, name, &zwlr_virtual_pointer_manager_v1_interface, 1);
    pointer = zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager, NULL);
    zwlr_virtual_pointer_manager_v1_destroy(manager);
}
static void removed(void *data, struct wl_registry *registry, uint32_t name) {}
static const struct wl_registry_listener listener = {global, removed};

static gboolean command(GIOChannel *input, GIOCondition condition, gpointer data) {
    char *line = NULL;
    if (g_io_channel_read_line(input, &line, NULL, NULL, NULL) != G_IO_STATUS_NORMAL)
        return G_SOURCE_REMOVE;
    uint32_t t = g_get_monotonic_time() / 1000;
    unsigned x, y;
    if (sscanf(line, "set %u %u", &x, &y) == 2)
        zwlr_virtual_pointer_v1_motion_absolute(pointer, t, x, y, 1536, 864);
    else if (strstr(line, "button4"))
        zwlr_virtual_pointer_v1_axis(pointer, t, WL_POINTER_AXIS_VERTICAL_SCROLL, wl_fixed_from_int(-50));
    else
        zwlr_virtual_pointer_v1_button(pointer, t, 272, g_str_has_prefix(line, "press"));
    zwlr_virtual_pointer_v1_frame(pointer);
    g_free(line);
    return G_SOURCE_CONTINUE;
}

static void send_file(GtkWidget *widget, GdkDragContext *ctx, GtkSelectionData *data,
                      guint info, guint time, gpointer uri) {
    gchar *list[] = {uri, NULL};
    gtk_selection_data_set_uris(data, list);
}

int main(int argc, char **argv) {
    gtk_init(&argc, &argv);
    struct wl_display *display = gdk_wayland_display_get_wl_display(gdk_display_get_default());
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &listener, NULL);
    wl_display_roundtrip(display);
    g_assert(pointer);
    GtkWidget *window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(window), "Marco fixture");
    gtk_window_set_default_size(GTK_WINDOW(window), 240, 240);
    gtk_drag_source_set(window, GDK_BUTTON1_MASK, NULL, 0, GDK_ACTION_COPY);
    gtk_drag_source_add_uri_targets(window);
    gchar *uri = g_filename_to_uri(argv[1], NULL, NULL);
    g_signal_connect(window, "drag-data-get", G_CALLBACK(send_file), uri);
    gtk_widget_show_all(window);
    g_io_add_watch(g_io_channel_unix_new(0), G_IO_IN, command, NULL);
    gtk_main();
    g_free(uri);
}
