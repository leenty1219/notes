---
title: "commandDescription(withAppleEventClass:andAppleEventCode:)"
path: /documentation/foundation/nsscriptsuiteregistry/commanddescription(withappleeventclass:andappleeventcode:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/commanddescription(withappleeventclass:andappleeventcode:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# commandDescription(withAppleEventClass:andAppleEventCode:)

*Instance Method*

Returns the command description identified by a suite’s four-character Apple event code of the class (`eventClass`) and the four-character Apple event code of the command (`commandCode`).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func commandDescription(withAppleEventClass appleEventClassCode: FourCharCode, andAppleEventCode appleEventIDCode: FourCharCode) -> NSScriptCommandDescription?
```

## See Also

### Getting and Registering Command Descriptions

- [`commandDescriptions(inSuite:)`](commanddescriptions(insuite_)~2d9f8f.md) — Returns the command descriptions contained in the suite identified by `suiteName`.
- [`register(_:)`](register(__)-5mq91~fe1a7e.md) — Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.
