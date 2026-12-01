//! First start: connect this device to the SaveSync server (address + pairing code).

use crate::bridge::Cmd;
use crate::i18n::t;
use crate::ui::{self, ty, Pal, Variant};
use crate::State;
use rune::{col, row, text, El};

pub fn view(s: &State, p: &Pal) -> El {
    let mut form = col()
        .key("connect")
        .w(420.0)
        .padding(32.0)
        .gap(16.0)
        .radius(22.0)
        .fill(p.surface)
        .border(1.0, p.border_strong)
        .shadow(30.0, 80.0, p.shadow)
        .child(ui::logo(46.0))
        .child(text(t("Connect to your server")).font(ty::H1).color(p.text))
        .child(
            ui::para(t("Enter the address of your SaveSync server and a pairing code from its web console (Devices → Add device). The admin password works too."), ty::BODY, p.text2),
        )
        .child(field(p, &t("Server address"), &t("Also works behind a reverse proxy, with https."), ui::input(p, &s.server, "server", &t("nas.local or saves.example.com")).on_edit(|s: &mut State| &mut s.server)))
        .child(field(p, &t("Pairing code or admin password"), "", ui::input(p, &s.secret, "secret", "ABC-123").secure().on_edit(|s: &mut State| &mut s.secret).on_submit(|s: &mut State, _| submit(s))))
        .child(field(p, &t("This device's name"), "", ui::input(p, &s.device_name, "name", &t("Gaming PC")).on_edit(|s: &mut State| &mut s.device_name)));
    if let Some(e) = &s.connect_error {
        form = form.child(row().w_full().px(12.0).py(10.0).radius(10.0).fill(p.danger.alpha(0.14)).child(ui::para(e.clone(), ty::BODY_M, p.danger)));
    }
    form = form
        .child(
            ui::button(p, "connect-btn", &if s.connecting { t("Connecting…") } else { t("Connect") }, Variant::Primary)
                .w_full()
                .h(44.0)
                .on_press(submit),
        )
        .child(ui::para(t("No server yet? It is one `docker compose up -d` away, see the README."), ty::SMALL, p.text3));

    col()
        .w_full()
        .h_full()
        .center()
        .fill(p.bg)
        .radial_gradient([0.5, 0.0], [700.0, 420.0], [(0.0, p.accent.alpha(0.20)), (1.0, p.bg.alpha(0.0))])
        .child(form)
}

fn field(p: &Pal, label: &str, hint: &str, input: El) -> El {
    let mut c = col().gap(6.0).child(text(label.to_string()).font(ty::SMALL_M).color(p.text)).child(input);
    if !hint.is_empty() {
        c = c.child(ui::para(hint, ty::SMALL, p.text3));
    }
    c
}

fn submit(s: &mut State) {
    if s.connecting {
        return;
    }
    let server = s.server.text.trim().to_string();
    let secret = s.secret.text.trim().to_string();
    if server.is_empty() || secret.is_empty() {
        s.connect_error = Some(t("Enter the server address and a pairing code."));
        return;
    }
    s.connecting = true;
    s.connect_error = None;
    s.send(Cmd::Pair { server, secret, name: s.device_name.text.trim().to_string() });
}
