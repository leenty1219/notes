---
title: "objectiveCValue(for:)"
path: /documentation/foundation/objectivecconvertibleattributedstringkey/objectivecvalue(for:)
url: https://developer.apple.com/documentation/foundation/objectivecconvertibleattributedstringkey/objectivecvalue(for:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# objectiveCValue(for:)

*Type Method*

Returns an Objective-C typed value for a given value of this key’s type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func objectiveCValue(for value: Self.Value) throws -> Self.ObjectiveCValue
```

## Parameters

- `value`: The value to convert.

## Return Value

`value`, expressed as the Objective-C type defined by [`ObjectiveCValue`](objectivecvalue.md).

## Default Implementations

### ObjectiveCConvertibleAttributedStringKey Implementations

- [`objectiveCValue(for:)`](objectivecvalue(for_)-7whjv~14fc34.md) — Returns an Objective-C typed value for a given value of this key’s type.
- [`objectiveCValue(for:)`](objectivecvalue(for_)-97cif~329869.md) — Returns an Objective-C typed value for a given value of this key’s type.

## See Also

### Converting between Swift and Objective-C Types

- [`value(for:)`](value(for_)~458305.md) — Returns a value of this key’s type for a given Objective-C value.
