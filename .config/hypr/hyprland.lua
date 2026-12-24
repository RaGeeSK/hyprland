-- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- --
-- HYPRLAND LUA CONFIG (переведено из hyprland.conf)     --
-- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- -- --


------------------
---- MONITORS ----
------------------

-- See https://wiki.hypr.land/Configuring/Basics/Monitors/
-- В .conf стояло 1920x1080@179.99800 — монитор XSL HTM27G180 поддерживает 180 Гц
hl.monitor({
  output   = "HDMI-A-1",
  mode     = "1920x1080@180",
  position = "0x0",
  scale    = 1,
})


-- Fallback for laptops and displays with a different connector.
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })



---------------------
---- MY PROGRAMS ----
---------------------

-- Set programs that you use
local terminal    = "kitty"
local fileManager = "nautilus -w"
local menu        = "fuzzel"
local editor      = "zeditor"
local browser     = "zen-browser"
local locker      = "hyprlock"
local screenshot  = "hyprshot -m region -o ~/Pictures -- swappy -f %o"


-------------------
---- AUTOSTART ----
-------------------

-- See https://wiki.hypr.land/Configuring/Basics/Autostart/

hl.on("hyprland.start", function()
  hl.exec_cmd("awww-daemon")
  hl.exec_cmd("sleep 1 && awww img __HOME__/.config/teto/assets/wallpapers/night_city.jpg")
  -- waybar с защитой от дублей (reload не перезапускает уже запущенный)
  hl.exec_cmd("pgrep -x waybar >/dev/null || waybar")
  -- Снег: один процесс на сеанс.
  hl.exec_cmd("pgrep -x hyprsnow >/dev/null || hyprsnow")
  -- демон быстрых настроек: стартует скрыто, панель открывается мгновенно
  hl.exec_cmd("pgrep -x quicksettings >/dev/null || __HOME__/.local/bin/quicksettings --daemon")
  -- ciadpi не установлен (нет в репо) — раскомментируй после установки
  -- hl.exec_cmd("ciadpi -p 1080 -d 1")
  -- zapret/discord.sh не установлен (нет в репо) — раскомментируй после установки
  -- hl.exec_cmd("sleep 2 && __HOME__/.local/bin/zapret/discord.sh")
  hl.exec_cmd("dunst")
  -- Сохраняем обычный буфер обмена после закрытия приложения-источника.
  hl.exec_cmd("pgrep -x wl-clip-persist >/dev/null || wl-clip-persist --clipboard regular")
  -- История буфера обмена: watcher не стартует, пока не установлен cliphist
  hl.exec_cmd(
    "command -v cliphist >/dev/null && { pgrep -f '^(/usr/bin/)?wl-paste --watch cliphist store$' >/dev/null || wl-paste --watch cliphist store; }")
  -- polkit-агент для меню питания и GUI-прав (mate-polkit, GTK/Gruvbox)
  hl.exec_cmd("/usr/lib/mate-polkit/polkit-mate-authentication-agent-1")
  -- Применяем курсор на лету
  hl.exec_cmd("hyprctl setcursor Catppuccin-Ashen-Dark 18")
end)


-------------------------------
---- ENVIRONMENT VARIABLES ----
-------------------------------

-- See https://wiki.hypr.land/Configuring/Advanced-and-Cool/Environment-variables/

hl.env("XCURSOR_THEME", "Catppuccin-Ashen-Dark")
hl.env("XCURSOR_SIZE", "18")
hl.env("HYPRCURSOR_THEME", "Catppuccin-Ashen-Dark")
hl.env("HYPRCURSOR_SIZE", "18")
hl.env("QT_QPA_PLATFORMTHEME", "qt6ct")
hl.env("QT_STYLE_OVERRIDE", "kvantum")
-- Тёмная GTK-тема TokyoDark (для libadwaita-приложений)
hl.env("GTK_THEME", "TokyoDark")
hl.env("PATH", os.getenv("HOME") .. "/.local/bin:/usr/local/bin:/usr/bin:/bin")


-----------------------
----- PERMISSIONS -----
-----------------------

-- See https://wiki.hypr.land/Configuring/Advanced-and-Cool/Permissions/
-- Please note permission changes here require a Hyprland restart and are not applied on-the-fly
-- for security reasons

-- hl.config({
--   ecosystem = {
--     enforce_permissions = true,
--   },
-- })

-- hl.permission("/usr/(bin|local/bin)/grim", "screencopy", "allow")
-- hl.permission("/usr/(lib|libexec|lib64)/xdg-desktop-portal-hyprland", "screencopy", "allow")
-- hl.permission("/usr/(bin|local/bin)/hyprpm", "plugin", "allow")


-----------------------
---- LOOK AND FEEL ----
-----------------------

-- Refer to https://wiki.hypr.land/Configuring/Basics/Variables/
hl.config({
  general = {
    gaps_in                 = 5,
    gaps_out                = 4,

    border_size             = 0,

    col                     = {
      -- Ashen: активная рамка — красный акцент, неактивная — тёмно-серая
      active_border   = "rgba(b14242bf)",
      inactive_border = "rgba(32323299)",
    },

    -- Set to true to enable resizing windows by clicking and dragging on borders and gaps
    resize_on_border        = false,

    -- Зона захвата рамки для растягивания (активна при resize_on_border)
    extend_border_grab_area = 15,

    -- Please see https://wiki.hypr.land/Configuring/Advanced-and-Cool/Tearing/ before you turn this on
    allow_tearing           = false,

    layout                  = "dwindle",
  },

  decoration = {
    rounding         = 6,
    rounding_power   = 2,

    -- Change transparency of focused and unfocused windows
    active_opacity   = 1.0,
    inactive_opacity = 1.0,

    -- Затемнение неактивных окон
    dim_inactive     = true,
    dim_strength     = 0.12,

    shadow           = {
      enabled      = true,
      range        = 4,
      render_power = 3,
      color        = 0xee0e1116,
    },

    blur             = {
      enabled           = true,
      size              = 3,
      passes            = 1,
      ignore_opacity    = true,
      new_optimizations = true,
      vibrancy          = 0.1696,
    },
  },

  animations = {
    enabled = true,
  },
})

-- Default curves, see https://wiki.hypr.land/Configuring/Advanced-and-Cool/Animations/
hl.curve("easeOutQuint", { type = "bezier", points = { { 0.23, 1 }, { 0.32, 1 } } })
hl.curve("easeInOutCubic", { type = "bezier", points = { { 0.65, 0.05 }, { 0.36, 1 } } })
hl.curve("linear", { type = "bezier", points = { { 0, 0 }, { 1, 1 } } })
hl.curve("almostLinear", { type = "bezier", points = { { 0.5, 0.5 }, { 0.75, 1 } } })
hl.curve("quick", { type = "bezier", points = { { 0.15, 0 }, { 0.1, 1 } } })

-- Задаём анимации как в .conf (без spring, с bezier-кривыми)
hl.animation({ leaf = "global", enabled = true, speed = 10, bezier = "default" })
hl.animation({ leaf = "border", enabled = true, speed = 5.39, bezier = "easeOutQuint" })
hl.animation({ leaf = "windows", enabled = true, speed = 4.79, bezier = "easeOutQuint" })
hl.animation({ leaf = "fadeIn", enabled = true, speed = 1.73, bezier = "almostLinear" })
hl.animation({ leaf = "fadeOut", enabled = true, speed = 1.46, bezier = "almostLinear" })
hl.animation({ leaf = "fade", enabled = true, speed = 3.03, bezier = "quick" })
hl.animation({ leaf = "layers", enabled = true, speed = 3.81, bezier = "easeOutQuint" })
hl.animation({ leaf = "layersIn", enabled = true, speed = 4, bezier = "easeOutQuint", style = "fade" })
hl.animation({ leaf = "layersOut", enabled = true, speed = 1.5, bezier = "linear", style = "fade" })
hl.animation({ leaf = "fadeLayersIn", enabled = true, speed = 1.79, bezier = "almostLinear" })
hl.animation({ leaf = "fadeLayersOut", enabled = true, speed = 1.39, bezier = "almostLinear" })

hl.animation({ leaf = "workspaces", enabled = true, speed = 5, bezier = "default", style = "slide" })
hl.animation({ leaf = "windowsIn", enabled = true, speed = 6, bezier = "default", style = "slide" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 6, bezier = "default", style = "slidevert" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 10, bezier = "default", style = "slidevert" })
hl.animation({ leaf = "zoomFactor", enabled = true, speed = 7, bezier = "quick" })

-- Ref https://wiki.hypr.land/Configuring/Basics/Workspace-Rules/
-- "Smart gaps" / "No gaps when only"
-- uncomment all if you wish to use that.
-- hl.workspace_rule({ workspace = "w[tv1]", gaps_out = 0, gaps_in = 0 })
-- hl.workspace_rule({ workspace = "f[1]",   gaps_out = 0, gaps_in = 0 })
-- hl.window_rule({
--     name  = "no-gaps-wtv1",
--     match = { float = false, workspace = "w[tv1]" },
--     border_size = 0,
--     rounding    = 0,
-- })
-- hl.window_rule({
--     name  = "no-gaps-f1",
--     match = { float = false, workspace = "f[1]" },
--     border_size = 0,
--     rounding    = 0,
-- })

-- See https://wiki.hypr.land/Configuring/Layouts/Dwindle-Layout/ for more
hl.config({
  dwindle = {
    preserve_split = true, -- You probably want this
  },
})

-- See https://wiki.hypr.land/Configuring/Layouts/Master-Layout/ for more
hl.config({
  master = {
    new_status = "master",
  },
})

-- See https://wiki.hypr.land/Configuring/Layouts/Scrolling-Layout/ for more
hl.config({
  scrolling = {
    fullscreen_on_one_column = true,
  },
})

----------------
----  MISC  ----
----------------

hl.config({
  misc = {
    font_family             = "JetBrainsMono Nerd Font",
    force_default_wallpaper = -1,    -- Set to 0 or 1 to disable the anime mascot wallpapers
    disable_hyprland_logo   = false, -- If true disables the random hyprland logo / anime girl background. :(
  },
})


---------------
---- INPUT ----
---------------

hl.config({
  input = {
    -- Обе раскладки: американская и русская
    kb_layout     = "us,ru",
    kb_variant    = "",
    kb_model      = "",
    -- Переключение раскладки на Win + Space и Alt + Shift
    kb_options    = "grp:win_space_toggle,grp:alt_shift_toggle",
    kb_rules      = "",

    follow_mouse  = 1,

    sensitivity   = 0.045, -- -1.0 - 1.0, 0 means no modification.
    accel_profile = "flat",

    touchpad      = {
      natural_scroll = false,
    },
  },
})

-- See https://wiki.hypr.land/Configuring/Gestures
hl.gesture({ fingers = 3, direction = "horizontal", action = "workspace" })

-- Example per-device config
-- See https://wiki.hypr.land/Configuring/Keywords/#per-device-input-configs for more
-- hl.config({
--     device = {
--         name        = "epic-mouse-v1",
--         sensitivity = -0.5,
--     },
-- })


---------------------
---- KEYBINDINGS ----
---------------------

local mainMod = "SUPER" -- Sets "Windows" key as main modifier

hl.bind(mainMod .. " + Q", hl.dsp.exec_cmd(terminal))
hl.bind(mainMod .. " + C", hl.dsp.window.close())
-- Закомментировано в .conf (очень опасный бинд для выхода)
-- hl.bind(mainMod .. " + M", hl.dsp.exec_cmd("command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'"))
hl.bind(mainMod .. " + E", hl.dsp.exec_cmd(fileManager))
hl.bind(mainMod .. " + V", hl.dsp.window.float({ action = "toggle" }))
-- История буфера обмена: выбор через fuzzel, вставка через wl-copy
hl.bind(mainMod .. " + SHIFT + V",
  hl.dsp.exec_cmd("cliphist list | fuzzel --dmenu --prompt 'Clipboard: ' | cliphist decode | wl-copy"))
hl.bind(mainMod .. " + R", hl.dsp.exec_cmd(menu))
hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("__HOME__/.local/bin/quicksettings")) -- быстрые настройки
hl.bind(mainMod .. " + J", hl.dsp.layout("togglesplit"))                         -- dwindle only

-- Move focus with mainMod + arrow keys
hl.bind(mainMod .. " + left", hl.dsp.focus({ direction = "left" }))
hl.bind(mainMod .. " + right", hl.dsp.focus({ direction = "right" }))
hl.bind(mainMod .. " + up", hl.dsp.focus({ direction = "up" }))
hl.bind(mainMod .. " + down", hl.dsp.focus({ direction = "down" }))

-- Keyboard window movement and resize (40 px per step for floating windows).
for _, binding in ipairs({
  { "left", -40, 0 },
  { "right", 40, 0 },
  { "up", 0, -40 },
  { "down", 0, 40 },
}) do
  local direction, dx, dy = binding[1], binding[2], binding[3]
  hl.bind(mainMod .. " + SHIFT + " .. direction, function()
    local window = hl.get_active_window()
    if not window then return end
    if window.floating then
      hl.dispatch(hl.dsp.window.move({ x = dx, y = dy, relative = true }))
    else
      hl.dispatch(hl.dsp.window.move({ direction = direction }))
    end
  end, { repeating = true })
  hl.bind(mainMod .. " + CTRL + " .. direction,
    hl.dsp.window.resize({ x = dx, y = dy, relative = true }),
    { repeating = true })
end

-- Switch workspaces with mainMod + [0-9]
-- Move active window to a workspace with mainMod + SHIFT + [0-9]
for i = 1, 10 do
  local key = i % 10 -- 10 maps to key 0
  hl.bind(mainMod .. " + " .. key, hl.dsp.focus({ workspace = i }))
  hl.bind(mainMod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = i }))
end

-- Example special workspace (scratchpad)
hl.bind(mainMod .. " + S", hl.dsp.workspace.toggle_special("magic"))
hl.bind(mainMod .. " + SHIFT + S", hl.dsp.window.move({ workspace = "special:magic" }))

-- Scroll through existing workspaces with mainMod + scroll
hl.bind(mainMod .. " + mouse_down", hl.dsp.focus({ workspace = "r-1" }))
hl.bind(mainMod .. " + mouse_up", hl.dsp.focus({ workspace = "r+1" }))

-- МОИ ПРИКОЛЫ
hl.bind(mainMod .. " + Z", hl.dsp.exec_cmd("WAYLAND_DISPLAY= " .. editor))
hl.bind("Print", hl.dsp.exec_cmd(screenshot))
hl.bind("Home", hl.dsp.exec_cmd("hyprshot -m region --clipboard-only"))
hl.bind("CTRL + Home", hl.dsp.exec_cmd(screenshot))
hl.bind(mainMod .. " + SHIFT + T", hl.dsp.exec_cmd("screen-translator")) -- Локальный перевод области
hl.bind(mainMod .. " + B", hl.dsp.exec_cmd(browser))
hl.bind(mainMod .. " + L", hl.dsp.exec_cmd(locker))
hl.bind(mainMod .. " + M", hl.dsp.exec_cmd("prismlauncher"))
hl.bind(mainMod .. " + Y", hl.dsp.exec_cmd("spotify")) -- Spotify с темой Spicetify

hl.bind(mainMod .. " + T", hl.dsp.exec_cmd("Telegram"))
hl.bind(mainMod .. " + H", hl.dsp.exec_cmd("happ"))
-- Move/resize windows with mainMod + LMB/RMB and dragging
hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(mainMod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

-- Laptop multimedia keys for volume and LCD brightness
hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"),
  { locked = true, repeating = true })
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"),
  { locked = true, repeating = true })
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"),
  { locked = true, repeating = true })
hl.bind("XF86AudioMicMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"),
  { locked = true, repeating = true })
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%+"), { locked = true, repeating = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%-"), { locked = true, repeating = true })

-- Requires playerctl
hl.bind("XF86AudioNext", hl.dsp.exec_cmd("playerctl next"), { locked = true })
hl.bind("XF86AudioPause", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPlay", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPrev", hl.dsp.exec_cmd("playerctl previous"), { locked = true })


--------------------------------
---- WINDOWS AND WORKSPACES ----
--------------------------------

-- See https://wiki.hypr.land/Configuring/Basics/Window-Rules/
-- and https://wiki.hypr.land/Configuring/Basics/Workspace-Rules/

-- Example window rules that are useful

local suppressMaximizeRule = hl.window_rule({
  -- Ignore maximize requests from all apps. You'll probably like this.
  name           = "suppress-maximize-events",
  match          = { class = ".*" },

  suppress_event = "maximize",
})
-- suppressMaximizeRule:set_enabled(false)

hl.window_rule({
  -- Fix some dragging issues with XWayland
  name     = "fix-xwayland-drags",
  match    = {
    class      = "^$",
    title      = "^$",
    xwayland   = true,
    float      = true,
    fullscreen = false,
    pin        = false,
  },

  no_focus = true,
})

-- Layer rules also return a handle.
-- local overlayLayerRule = hl.layer_rule({
--     name  = "no-anim-overlay",
--     match = { namespace = "^my-overlay$" },
--     no_anim = true,
-- })
-- overlayLayerRule:set_enabled(false)

-- Hyprland-run windowrule
hl.window_rule({
  name  = "move-hyprland-run",
  match = { class = "hyprland-run" },

  move  = "20 monitor_h-120",
  float = true,
})

-- pavucontrol: компактное окно в левом верхнем углу
hl.window_rule({
  name  = "pavucontrol-compact",
  match = { class = "^org\\.pulseaudio\\.pavucontrol$" },

  float = true,
  size  = "740 400",
  move  = "monitor_w-749 35",
})

-- Переводчик: отдельное плавающее окно результата.
hl.window_rule({
  name  = "screen-translator-floating",
  match = { class = "^io\\.github\\.ragees\\.ScreenTranslator$" },
  float = true,
  size  = "640 400",
})
