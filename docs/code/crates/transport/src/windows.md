# Windows pipe client

Tokio ClientOptions opens a Windows named pipe. The instance is exactly 32 hexadecimal characters and the path is built under the local pipe namespace, never accepted from arbitrary input. A three-second deadline covers asynchronous exchange; cancellation drops the handle. The response is bounded but not authenticated by this function; caller must authenticate it separately. The synchronous open call is not independently preemptible. No retries or server discovery are implemented.

Security gate: do not call with real secrets until server identity is verified, pipe squatting and impersonation are addressed, explicit current-user ACL and remote rejection are implemented, and per-connection keys are provisioned securely. A local path does not prove server identity. No listener exists. Rewrite the client using AsyncReadExt and AsyncWriteExt; test invalid instance and timeout with a controlled Windows fixture.
