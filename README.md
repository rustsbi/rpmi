# rpmi

[RISC-V RPMI 1.0](https://github.com/riscv-non-isa/riscv-rpmi/tree/v1.0)
constants, field encodings, and `#[repr(C)]` data layouts. `no_std`, no
dependencies. The crate describes the RPMI v1.0 protocol. Transport algorithms,
message encoding/decoding, hardware access, and service policy belong to the
implementing firmware.

| Modules | Purpose |
| --- | --- |
| `Queue`, `message`, `status`, `base` | Shared-memory layout, message fields, statuses, discovery |
| `hsm`, `system_reset`, `system_suspend`, `system_msi` | Hart/system control, interrupts |
| `clock`, `voltage`, `device_power`, `cppc`, `performance` | Power and performance, including service-specific fast-channels |
| `management_mode`, `ras_agent`, `request_forward` | Management, errors, forwarding |
| `mpxy`, `service_group` | SBI MPXY integration and ID ranges |

Only definitions from the ratified RPMI v1.0 specification are included.
Probe service-group support on the target. Multi-byte fields in the shared-memory
transport use little-endian encoding. Zero-length arrays mark variable tails;
their storage is not included in `size_of`. These types perform no I/O.

`tests/standard.rs` checks service IDs and layouts against the pinned specification.

Contributions are welcomed!
