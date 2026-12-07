---
title: "localizedString(from:number:)"
path: /documentation/foundation/numberformatter/localizedstring(from:number:)
url: https://developer.apple.com/documentation/foundation/numberformatter/localizedstring(from:number:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(from:number:)

*Type Method*

Returns a localized number string with the specified style.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(from num: NSNumber, number nstyle: NumberFormatter.Style) -> String
```

## Parameters

- `num`: The number to localize
- `nstyle`: The localization style to use. See [`NumberFormatter.Style`](style.md) for the supported values.

## Return Value

An appropriately formatted `NSString`.

## See Also

### Converting Between Numbers and Strings

- [`getObjectValue(_:for:range:)`](getobjectvalue(__for_range_)~aa96df.md) — Returns by reference a cell-content object after creating it from a range of characters in a given string.
- [`number(from:)`](number(from_)~2c5e2c.md) — Returns an [`NSNumber`](../nsnumber.md) object created by parsing a given string.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string containing the formatted value of the provided number object.
