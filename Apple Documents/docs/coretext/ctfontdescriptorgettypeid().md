---
title: "CTFontDescriptorGetTypeID()"
path: /documentation/coretext/ctfontdescriptorgettypeid()
url: https://developer.apple.com/documentation/coretext/ctfontdescriptorgettypeid()
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontDescriptorGetTypeID()

*Function*

Returns the type identifier for Core Text font descriptor references.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontDescriptorGetTypeID() -> CFTypeID
```

## Return Value

The identifier for the [`CTFontDescriptor`](ctfontdescriptor.md) opaque type.
