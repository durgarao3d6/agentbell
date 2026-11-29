# Capability boundary
The main window has no core or plugin permissions. Registered application commands are a separate boundary and must enforce their own authorization and input rules. No remote origins. Test that shell and filesystem plugin calls are unavailable. Do not add broad permissions for convenience.
