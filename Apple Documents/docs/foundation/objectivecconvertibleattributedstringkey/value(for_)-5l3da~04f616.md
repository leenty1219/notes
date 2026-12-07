---
title: "value(for:)"
path: /documentation/foundation/objectivecconvertibleattributedstringkey/value(for:)-5l3da
url: https://developer.apple.com/documentation/foundation/objectivecconvertibleattributedstringkey/value(for:)-5l3da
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
