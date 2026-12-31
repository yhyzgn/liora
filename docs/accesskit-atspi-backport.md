# Linux AT-SPI support with official GPUI 0.3

The [workspace lockfile](../Cargo.lock) selects AccessKit 0.25.2 and the [crates.io AT-SPI adapter 0.21.2](https://docs.rs/crate/accesskit_atspi_common/0.21.2/source/src/node.rs). The workspace has no AccessKit patch. Hosts following the [GPUI adoption guide](../apps/liora-docs/content/pages/adoption.md#dependency-shape) can remove the previous AccessKit path override when migrating to this graph.

## Native observations

The following results came from Gallery on Linux under Xvfb with a private AT-SPI bus and registry. A property on the GPUI node and the corresponding desktop state or attribute are separate verification points.

| Property | Observed through AT-SPI |
| --- | --- |
| Busy | Loading reported Busy. |
| Disabled | Disabled omitted Enabled and Sensitive. Primary reported both. |
| Expansion | Accordion headers omitted Expandable and Expanded both before and after switching panels. |
| Heading level | Heading nodes had no `level` object attribute. |
| Current item | The final Breadcrumb label lacked `current:page`. |

Applications relying on the last three mappings should treat them as compatibility gaps. Preserve the existing control roles, names and SDK properties so a future adapter can project them. These observations cover the inspected nodes only. Screen-reader announcements, macOS and Windows require separate tests.

## Verification

Run the same source checks as CI and SDK release preflight, then inspect the host's resolved graph.

```sh
python3 scripts/audit_sdk_policy.py
python3 scripts/test_audit_sdk_policy.py -v
cargo tree --locked -i accesskit_atspi_common
```

The audit rejects a missing, duplicated, path-based or Git-based adapter in the workspace lockfile. Downstream applications resolve their own lockfiles. Repeat the native checks against their controls after each adapter change. Inspect the state set of enabled, loading and disabled buttons, toggle an Accordion header, then read the object attributes on a heading and the current navigation item.

The [native check](../scripts/atspi_native.py) starts Xvfb, a private D-Bus session, an AT-SPI registry and a fresh Gallery. It requires Python with pyatspi, xdotool, xvfb-run, gdbus, dbus-run-session, a Vulkan driver, and the Fedora AT-SPI paths `/usr/share/defaults/at-spi2/accessibility.conf` and `/usr/libexec/at-spi2-registryd`. Set `VK_DRIVER_FILES` to the local software Vulkan driver manifest if needed.

```sh
cargo build --locked -p liora-gallery --bin liora-gallery
python3 scripts/atspi_native.py
```

On adapter 0.21.2 this prints `Busy and Disabled passed`, switches Accordion panels, checks the level-three section heading and the current Breadcrumb label, then fails with the missing mappings. A missing node or an unavailable bus is a fixture error and must be investigated separately.

## Historical sources

The previous adapter was based on [0.19.1](https://crates.io/crates/accesskit_atspi_common/0.19.1) at [c88605b9](https://github.com/AccessKit/accesskit/tree/c88605b96d04431f9c3c792464a0f2f253480e94/platforms/atspi-common). Liora backported the Busy mapping from [#780](https://github.com/AccessKit/accesskit/commit/58412b89d64a00b2f79563c2ae8dc6b9e06cb68e) and the disabled-control correction from [#788](https://github.com/AccessKit/accesskit/commit/6ee0558b6315b3ef1594db24ce45a030ecac7cb5). Upstream now supplies both.

Expansion, heading level and current item were Liora extensions. Their implementation and regression tests remain in the [pre-migration source](https://github.com/yhyzgn/liora/tree/c9f4aee9a75099fc1f8917a04957ee335b2d97de/third_party/accesskit_atspi_common). See the [GPUI migration notes](gpui-latest-upgrade.md) for the rollback boundary.
