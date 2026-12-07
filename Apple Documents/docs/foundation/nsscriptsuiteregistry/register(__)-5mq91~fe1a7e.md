---
title: "register(_:)"
path: /documentation/foundation/nsscriptsuiteregistry/register(_:)-5mq91
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/register(_:)-5mq91
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# register(_:)

*Instance Method*

Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func register(_ commandDescription: NSScriptCommandDescription)
```

## Discussion

Also registers with the single, shared instance of [`NSAppleEventManager`](../nsappleeventmanager.md) to handle incoming Apple events that should be handled by the command.

## See Also

### Related Documentation

- [`register(_:)`](register(__)-9aplw~ea696b.md) — Registers class description `classDescription` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the class name.
- [`loadSuite(with:from:)`](loadsuite(with_from_)~ac771c.md) — Loads the suite definition encapsulated in `dictionary`; previously, this suite definition was parsed from a `.scriptSuite` property list contained in a framework or in `bundle`.

### Getting and Registering Command Descriptions

- [`commandDescriptions(inSuite:)`](commanddescriptions(insuite_)~2d9f8f.md) — Returns the command descriptions contained in the suite identified by `suiteName`.
- [`commandDescription(withAppleEventClass:andAppleEventCode:)`](commanddescription(withappleeventclass_andappleeventcode_)~2cfe80.md) — Returns the command description identified by a suite’s four-character Apple event code of the class (`eventClass`) and the four-character Apple event code of the command (`commandCode`).
