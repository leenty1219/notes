---
title: "init(contentsOfFile:)"
path: /documentation/foundation/nsmutablecharacterset/init(contentsoffile:)
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/init(contentsoffile:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOfFile:)

*Initializer*

Returns a character set read from the bitmap representation stored in the file a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(contentsOfFile fName: String)
```

## See Also

### Creating Custom Character Sets

- [`init(charactersIn:)`](init(charactersin_)~8d3746.md) — Returns a character set containing the characters in a given string.
- [`init(range:)`](init(range_)~7e843b.md) — Returns a character set containing characters with Unicode values in a given range.
- [`init(bitmapRepresentation:)`](init(bitmaprepresentation_)~be2075.md) — Returns a character set containing characters determined by a given bitmap representation.
