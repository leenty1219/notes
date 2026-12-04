---
title: "commandDescriptions(inSuite:)"
path: /documentation/foundation/nsscriptsuiteregistry/commanddescriptions(insuite:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/commanddescriptions(insuite:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# commandDescriptions(inSuite:)

*Instance Method*

Returns the command descriptions contained in the suite identified by `suiteName`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func commandDescriptions(inSuite suiteName: String) -> [String : NSScriptCommandDescription]?
```

## Discussion

Each command description (instance of [`NSScriptCommandDescription`](../nsscriptcommanddescription.md)) in the returned dictionary is identified by command name.

## See Also

### Getting and Registering Command Descriptions

- [`commandDescription(withAppleEventClass:andAppleEventCode:)`](commanddescription(withappleeventclass_andappleeventcode_)~2cfe80.md) — Returns the command description identified by a suite’s four-character Apple event code of the class (`eventClass`) and the four-character Apple event code of the command (`commandCode`).
- [`register(_:)`](register(__)-5mq91~fe1a7e.md) — Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.
