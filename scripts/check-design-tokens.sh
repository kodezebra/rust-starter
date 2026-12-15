#!/bin/sh
# Guard the shared-ui design contract in product screens.
# Named roles live in crates/app-egui/src/theme.rs (values) and
# crates/shared-ui (mechanism); a screen that needs a new colour, type size
# or dialog adds a named token there instead of inventing a literal.
set -eu

cd "$(dirname "$0")/.."
src=crates/app-egui/src
status=0

fail() {
    printf 'design-system: %s\n' "$1" >&2
    status=1
}

# Raw colours in a screen are untraceable. Named roles live in theme.rs
# (Rgb::hex is the palette home and is allowed there).
if grep -REn --include='*.rs' --exclude='theme.rs' 'Color32::from_rgb[(]' "$src"; then
    fail 'raw colour literal in a product screen (use a named palette role)'
fi

# A size literal is an invisible extra step in the type scale.
if grep -REn --include='*.rs' 'FontId::(proportional|new)[(][[:space:]]*[0-9]' "$src"; then
    fail 'literal font size in a product screen (use a TYPE step)'
fi

# Every modal shares one frame; none exists yet outside a helper. New
# dialogs go through a single shared modal helper, never bare Modal::new.
if grep -REn --include='*.rs' 'Modal::new[(]' "$src"; then
    fail 'bare Modal::new in a product screen (use the shared modal helper)'
fi

# All screens use the shared button/input vocabulary (clinic/POS tiers),
# never bare egui buttons/TextEdits. The showcase screen is a delegate
# with no widgets of its own.
for migrated in app_shell.rs host_banner.rs linux_network.rs network_screen.rs note_editor.rs notes_screen.rs role_picker.rs settings_screen.rs windows_network.rs; do
    if grep -REn 'ui\.(button|small_button)[(]|add_enabled|Button::new|TextEdit::(singleline|multiline)[(]' "$src/screens/$migrated"; then
        fail "bare button/TextEdit in migrated screen $migrated (use shared-ui components)"
    fi
done

if [ "$status" -ne 0 ]; then
    exit 1
fi
printf 'design-system: token rules satisfied\n'
