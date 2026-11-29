# Stream framing

Streams do not preserve message boundaries. Prefix each authenticated frame with a four-byte big-endian length. Validate that length before allocating or reading the body. read_exact handles partial reads and rejects premature EOF. write_all handles partial writes. The outer length is not authenticated; the inner protocol verifies its own authenticated length. Synchronous helpers have no deadline and are intended for bounded test streams, not untrusted live connections. Rewrite the helpers and test short reads, maximum length and concatenated frames.
