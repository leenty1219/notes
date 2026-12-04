---
title: "version(forClassName:)"
path: /documentation/foundation/nscoder/version(forclassname:)
url: https://developer.apple.com/documentation/foundation/nscoder/version(forclassname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# version(forClassName:)

*Instance Method*

This method is present for historical reasons and is not used with keyed archivers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func version(forClassName className: String) -> Int
```

## Return Value

The version in effect for the class named `className` or `NSNotFound` if no class named `className` exists.

## Discussion

The version number does apply not to `NSKeyedArchiver`/`NSKeyedUnarchiver`.  A keyed archiver does not encode class version numbers.

## See Also

### Getting Version Information

- [`systemVersion`](systemversion.md) — The system version in effect for the archive.
