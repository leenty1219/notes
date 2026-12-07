---
title: "CMBlockBufferGetTypeID()"
path: /documentation/coremedia/cmblockbuffergettypeid()
url: https://developer.apple.com/documentation/coremedia/cmblockbuffergettypeid()
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferGetTypeID()

*Function*

Returns the type identifier for block buffer objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferGetTypeID() -> CFTypeID
```

## Return Value

Returns the `CFTypeID` corresponding to `CMBlockBuffer`.

## Discussion

Obtains the CoreFoundation type ID for the `CMBlockBuffer` type.
