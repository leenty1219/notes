---
title: "value(for:)"
path: /documentation/foundation/objectivecconvertibleattributedstringkey/value(for:)
url: https://developer.apple.com/documentation/foundation/objectivecconvertibleattributedstringkey/value(for:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# value(for:)

*Type Method*

Returns a value of this key’s type for a given Objective-C value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func value(for object: Self.ObjectiveCValue) throws -> Self.Value
```

## Parameters

- `object`: The Objective-C value to convert.

## Return Value

`object`, expressed as this key’s type.

## Default Implementations

### ObjectiveCConvertibleAttributedStringKey Implementations

- [`value(for:)`](value(for_)-5ggbb~9eb51b.md) — Returns a value of this key’s type for a given Objective-C value.
- [`value(for:)`](value(for_)-5l3da~04f616.md) — Returns a value of this key’s type for a given Objective-C value.

## See Also

### Converting between Swift and Objective-C Types

- [`objectiveCValue(for:)`](objectivecvalue(for_)~f42ca9.md) — Returns an Objective-C typed value for a given value of this key’s type.
