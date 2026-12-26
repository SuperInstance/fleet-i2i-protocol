# Changelog
All notable changes will be documented here.
## [0.2.0]
### Fixed
- `Router::reply` no longer sets `reply_to`, so a reply to a reply reaches the other agent.
- `InMemoryTransport::receive` is first in, first out.
- Text round trips keep the body and header values exactly.
- Removed `examples/tutorial.rs`, which did not compile; the README tutorials are compiled as tests.
- Capability advertisements are sent in the text block form and reach `on_capability`.
- Joining a group twice no longer delivers twice.
- `send` handles `any:` addresses.
### Changed
- `multicast` fails, delivering nothing, if a member is not a peer.
- Empty address names, repeated headers and header lines without a colon are errors.
  New `ParseError` variants `InvalidHeader` and `DuplicateHeader`.

## [0.1.0] - 2026-06-08
### Added
- Initial release
