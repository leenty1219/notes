---
title: "register(_:)"
path: /documentation/foundation/nsscriptsuiteregistry/register(_:)-9aplw
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/register(_:)-9aplw
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# register(_:)

*Instance Method*

Registers class description `classDescription` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the class name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func register(_ classDescription: NSScriptClassDescription)
```

## See Also

### Related Documentation

- [`loadSuite(with:from:)`](loadsuite(with_from_)~ac771c.md) — Loads the suite definition encapsulated in `dictionary`; previously, this suite definition was parsed from a `.scriptSuite` property list contained in a framework or in `bundle`.
- [`register(_:)`](register(__)-5mq91~fe1a7e.md) — Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.

### Getting and Registering Class Descriptions

- [`classDescriptions(inSuite:)`](classdescriptions(insuite_)~86546b.md) — Returns the class descriptions contained in the suite identified by `suiteName`.
- [`classDescription(withAppleEventCode:)`](classdescription(withappleeventcode_)~49d977.md) — Returns the class description associated with the given four-character Apple event code, `code`.
