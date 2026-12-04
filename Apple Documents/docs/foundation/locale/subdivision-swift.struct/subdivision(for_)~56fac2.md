---
title: "subdivision(for:)"
path: /documentation/foundation/locale/subdivision-swift.struct/subdivision(for:)
url: https://developer.apple.com/documentation/foundation/locale/subdivision-swift.struct/subdivision(for:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# subdivision(for:)

*Type Method*

Returns the subdivision representing the given region as a whole.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func subdivision(for region: Locale.Region) -> Locale.Subdivision
```

## Parameters

- `region`: A region to represent as a subdivision.

## Return Value

A subdivision that represents the entire region.

## Discussion

For example, this method returns a subdivision with the `uszzzz` identifier for the entire US region.

## See Also

### Creating a subdivision

- [`init(_:)`](init(__)~00a2b9.md) — Creates a sudivision from a Unicode identifier.
- [`init(stringLiteral:)`](init(stringliteral_)~548cd7.md) — Creates a sudivision from a Unicode identifier as a string literal.
