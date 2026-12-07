---
title: "init(source:)"
path: /documentation/foundation/nsapplescript/init(source:)
url: https://developer.apple.com/documentation/foundation/nsapplescript/init(source:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(source:)

*Initializer*

Initializes a newly allocated script instance from the passed source.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init?(source: String)
```

## Parameters

- `source`: A string containing the source code of a script.

## Return Value

The initialized script object, `nil` if an error occurs.

## Discussion

This method is a designated initializer for `NSAppleScript`.

## See Also

### Initializing a Script

- [`init(contentsOf:error:)`](init(contentsof_error_)~0232a1.md) — Initializes a newly allocated script instance from the source identified by the passed URL.
