---
title: "itemFormatter"
path: /documentation/foundation/listformatter/itemformatter
url: https://developer.apple.com/documentation/foundation/listformatter/itemformatter
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# itemFormatter

*Instance Property*

An object that formats each item in the list.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var itemFormatter: Formatter? { get set }
```

## Discussion

If this property isn’t set, the list formatter falls back to the item’s [`description(withLocale:)`](../nsarray/description(withlocale_)~61f96a.md) or [`localizedDescription`](../progress/localizeddescription.md) methods if implemented. If those methods aren’t implemented, the formatter uses [`description`](../../objectivec/nsobjectprotocol/description.md) instead.

## See Also

### Configuring Formatter Options

- [`locale`](locale.md) — The locale to use when formatting items in the list.
