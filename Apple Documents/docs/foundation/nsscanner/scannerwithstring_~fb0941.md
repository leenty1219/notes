---
title: "scannerWithString:"
path: /documentation/foundation/nsscanner/scannerwithstring:
url: https://developer.apple.com/documentation/foundation/nsscanner/scannerwithstring:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scannerWithString:

*Type Method*

Returns an `NSScanner` object that scans a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) scannerWithString:(NSString *) string;
```

## Parameters

- `string`: The string to scan.

## Return Value

An `NSScanner` object that scans `aString`.

## Discussion

Sets the string to scan by invoking [`init(string:)`](../scanner/init(string_)~61b880.md) with `aString`.

## See Also

### Related Documentation

- [String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/introStrings.html#//apple_ref/doc/uid/10000035i)

### Creating a Scanner

- [`localizedScanner(with:)`](../scanner/localizedscanner(with_)~253d21.md) — Returns an `NSScanner` object that scans a given string according to the user’s default locale.
- [`init(string:)`](../scanner/init(string_)~61b880.md) — Returns an `NSScanner` object initialized to scan a given string.
