---
title: "string(from:)"
path: /documentation/foundation/listformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/listformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# string(from:)

*Instance Method*

Creates a formatted string for an array of items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func string(from items: [Any]) -> String?
```

## Parameters

- `items`: An array of objects to format as a list.

## Return Value

A formatted string representing the list of objects in an array. Returns `nil` if the formatter can’t generate a description for all objects in the array, or if `obj` is `nil`.

## Discussion

The list formatter uses [`itemFormatter`](itemformatter.md) to format each item in the array. If [`itemFormatter`](itemformatter.md) doesn’t apply to a particular item, the list formatter falls back to the item’s [`description(withLocale:)`](../nsarray/description(withlocale_)~61f96a.md) or [`localizedDescription`](../progress/localizeddescription.md) if implemented. If those methods aren’t implemented, the formatter uses [`description`](../../objectivec/nsobjectprotocol/description.md) instead.

## See Also

### Converting Arrays to Formatted Lists

- [`string(for:)`](string(for_)~5fe107.md) — Creates a formatted string for an array of items.
- [`localizedString(byJoining:)`](localizedstring(byjoining_)~a21be3.md) — Constructs a formatted string from an array of strings that uses the list format specific to the current locale.
