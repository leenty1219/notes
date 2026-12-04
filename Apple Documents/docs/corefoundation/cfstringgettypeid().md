---
title: "CFStringGetTypeID()"
path: /documentation/corefoundation/cfstringgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfstringgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetTypeID()

*Function*

Returns the type identifier for the CFString opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFString opaque type.

## Discussion

CFMutableString objects have the same type identifier as CFString objects.

## See Also

### Getting String Properties

- [`CFShowStr(_:)`](cfshowstr(__)~66573c.md) — Prints the attributes of a string during debugging.
