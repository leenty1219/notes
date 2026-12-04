---
title: "CFCharacterSetGetTypeID()"
path: /documentation/corefoundation/cfcharactersetgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetGetTypeID()

*Function*

Returns the type identifier of the CFCharacterSet opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetGetTypeID() -> CFTypeID
```

## Return Value

The type identifier of the CFCharacterSet opaque type.

## Discussion

CFMutableCharacterSet objects have the same type identifier as CFCharacterSet objects.
