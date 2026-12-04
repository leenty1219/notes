---
title: "init(string:)"
path: /documentation/foundation/scanner/init(string:)
url: https://developer.apple.com/documentation/foundation/scanner/init(string:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:)

*Initializer*

Returns an `NSScanner` object initialized to scan a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(string: String)
```

## Parameters

- `string`: The string to scan.

## Return Value

An `NSScanner` object initialized to scan `aString` from the beginning. The returned object might be different than the original receiver.

## See Also

### Creating a Scanner

- [`localizedScanner(with:)`](localizedscanner(with_)~253d21.md) — Returns an `NSScanner` object that scans a given string according to the user’s default locale.
