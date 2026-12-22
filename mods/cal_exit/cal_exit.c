#define WIN32_LEAN_AND_MEAN
#include <stddef.h>
#include <windows.h>
#include <vise.h>

static const vise_host_api_v1 *g_host = NULL;
static vise_handle_t g_entry = {0u, 0u};

static int32_t VISE_CALL on_exit_select(void *user, vise_handle_t entry)
{
    (void)user;
    (void)entry;
    if (g_host && g_host->log) {
        static const char msg[] = "cal_exit: exiting game from pause menu";
        vise_str_view_t view = {msg, sizeof(msg) - 1u};
        g_host->log(g_host->ctx, VISE_LOG_INFO, view);
    }
    ExitProcess(0u);
#ifdef _MSC_VER
#pragma warning(suppress: 4702)
#endif
    return 1;
}

VISE_PLUGIN_ENTRY_LINKAGE VISE_PLUGIN_EXPORT vise_status_t VISE_CALL
vise_plugin_init(const vise_host_api_v1 *host, vise_plugin_info_v1 *info)
{
    if (!info) {
        return VISE_ERR_INVALID_ARG;
    }
    info->size = sizeof(*info);
    info->abi_major = VISE_ABI_MAJOR;
    info->abi_minor = VISE_ABI_MINOR;
    info->name.data = "cal_exit";
    info->name.len = sizeof("cal_exit") - 1u;
    info->version.data = "0.9.0";
    info->version.len = sizeof("0.9.0") - 1u;
    info->author.data = "Cal";
    info->author.len = sizeof("Cal") - 1u;

    if (!vise_host_compatible(host) || !host->register_pause_entry) {
        return VISE_ERR_ABI_MISMATCH;
    }
    g_host = host;

    vise_pause_entry_desc_v1 desc;
    ZeroMemory(&desc, sizeof(desc));
    desc.size = sizeof(desc);
    desc.flags = 0u;
    desc.label.data = "Exit Game";
    desc.label.len = sizeof("Exit Game") - 1u;
    desc.on_select = on_exit_select;
    desc.on_command = NULL;
    desc.user = NULL;
    desc.icon_kind = VISE_PAUSE_ICON_STOCK;
    desc.icon_index = 6u; /* Stock Quit icon */
    desc.icon_key = 0u;

    {
        vise_status_t st = host->register_pause_entry(host->ctx, &desc, &g_entry);
        if (st != VISE_OK && st != VISE_ERR_NOT_SUPPORTED && st != VISE_ERR_UNAVAILABLE) {
            return st;
        }
    }
    return VISE_OK;
}

VISE_PLUGIN_ENTRY_LINKAGE VISE_PLUGIN_EXPORT void VISE_CALL
vise_plugin_shutdown(const vise_host_api_v1 *host)
{
    if (host && host->unregister_pause_entry && g_entry.id != 0u) {
        host->unregister_pause_entry(host->ctx, g_entry);
    }
    g_entry.id = 0u;
    g_entry.generation = 0u;
    g_host = NULL;
}
