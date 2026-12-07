---
title: "init(contentsOf:error:)"
path: /documentation/foundation/nsapplescript/init(contentsof:error:)
url: https://developer.apple.com/documentation/foundation/nsapplescript/init(contentsof:error:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(contentsOf:error:)

*Initializer*

Initializes a newly allocated script instance from the source identified by the passed URL.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init?(contentsOf url: URL, error errorInfo: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```

## Parameters

- `url`: A URL that locates a script, in either text or compiled form.
- `errorInfo`: On return, if an error occurs, a pointer to an error information dictionary.

## Return Value

The initialized script object, `nil` if an error occurs.

## Discussion

This method is a designated initializer for `NSAppleScript`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Initializing a Script

- [`init(source:)`](init(source_)~329c93.md) — Initializes a newly allocated script instance from the passed source.
