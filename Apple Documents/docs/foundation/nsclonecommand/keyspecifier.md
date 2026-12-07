---
title: "keySpecifier"
path: /documentation/foundation/nsclonecommand/keyspecifier
url: https://developer.apple.com/documentation/foundation/nsclonecommand/keyspecifier
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# keySpecifier

*Instance Property*

Returns a specifier for the object or objects to be cloned.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var keySpecifier: NSScriptObjectSpecifier { get }
```

## Return Value

A specifier for the object or objects to be cloned.

## Discussion

For example, the specifier may indicate that a document’s third rectangle should be cloned. The returned specifier is valid only in the context of the `NSCloneCommand` object; for example, if you send the specifier a [`container`](../nsscriptobjectspecifier/container.md) message, the result is `nil`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Working with specifiers

- [`setReceiversSpecifier(_:)`](setreceiversspecifier(__)~0f611d.md) — Sets the receiver’s object specifier;.
