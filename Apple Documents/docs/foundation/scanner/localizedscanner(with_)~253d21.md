---
title: "localizedScanner(with:)"
path: /documentation/foundation/scanner/localizedscanner(with:)
url: https://developer.apple.com/documentation/foundation/scanner/localizedscanner(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedScanner(with:)

*Type Method*

Returns an `NSScanner` object that scans a given string according to the user’s default locale.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedScanner(with string: String) -> Any
```

## Parameters

- `string`: The string to scan.

## Return Value

An `NSScanner` object that scans `aString` according to the user’s default locale.

## Discussion

Sets the string to scan by invoking [`init(string:)`](init(string_)~61b880.md) with `aString`. The locale is set with [`Scanner`](../scanner.md).

## See Also

### Creating a Scanner

- [`init(string:)`](init(string_)~61b880.md) — Returns an `NSScanner` object initialized to scan a given string.
