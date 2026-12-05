kind: test-only: flaky launcher_service listener test (ROADMAP O25)
---
The flaky `a_listener_at_the_announced_address_is_found_and_a_closed_port_is_not` test no longer depends on one just-closed port staying silent; it tries up to 20 fresh ports. Cause not proven. Verified: the test passes, and still fails when `daemon_listening` always returns true.
