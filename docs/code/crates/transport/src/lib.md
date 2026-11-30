# Stream framing and bounded I/O
## Foundations and history
Unix popularized uniform byte-stream interfaces in the 1970s. A stream transports bytes, not necessarily application messages. Learn buffers, endianness, partial reads, EOF and Rust Read/Write traits. A length prefix is analogous to a parcel label specifying how much content follows.
## Implementation
MIN_FRAME is 45; MAX_FRAME adds protocol body cap to 45. checked_length rejects out-of-range sizes before allocation. read_frame reads exactly four bytes, decodes big-endian u32, validates length, allocates and reads exactly the frame. write_frame validates before writing prefix and body using write_all. Neither guarantees atomic writes or authentication. connection is portable; windows is conditionally compiled. Cost is linear in frame length.
## Perspectives and trade-offs
Delimiter framing needs escaping; fixed-size frames waste space; length prefixes need caps. TCP, pipes and files can implement Read/Write; async equivalents avoid blocking an executor. HTTP and established RPC protocols offer higher-level framing. Bounds do not prevent slow-reader denial of service; deadlines belong to the caller.
## Tests and independent work
round_trip checks encoded frame recovery; rejects_invalid_length_before_body_read tests 0,44 and u32 max; rejects_truncated_frame checks EOF. Run cargo test -p agentbell-transport. Implement a toy length-prefixed file reader; simulate partial reads and writes. Explain why one read is not one message and why validation precedes allocation.
## Suggested references (unchecked)
https://doc.rust-lang.org/std/io/trait.Read.html (partial reads); https://www.rfc-editor.org/rfc/rfc9293 (TCP streams); Stevens, Unix Network Programming (I/O models).

## Windows creation boundary

The Windows-only module declaration isolates the Win32 FFI and grants it the sole unsafe lint exception.

## Windows Credential Manager

The windows_credentials module provides safe, typed access to the Windows credential lifecycle. The unsafe Win32 calls remain inside windows_boundary.
