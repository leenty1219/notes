---
title: "classDescriptions(inSuite:)"
path: /documentation/foundation/nsscriptsuiteregistry/classdescriptions(insuite:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/classdescriptions(insuite:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# classDescriptions(inSuite:)

*Instance Method*

Returns the class descriptions contained in the suite identified by `suiteName`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func classDescriptions(inSuite suiteName: String) -> [String : NSScriptClassDescription]?
```

## Discussion

Each class description (instance of [`NSScriptClassDescription`](../nsscriptclassdescription.md)) in the returned dictionary is identified by class name.

## See Also

### Getting and Registering Class Descriptions

- [`classDescription(withAppleEventCode:)`](classdescription(withappleeventcode_)~49d977.md) — Returns the class description associated with the given four-character Apple event code, `code`.
- [`register(_:)`](register(__)-9aplw~ea696b.md) — Registers class description `classDescription` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the class name.
