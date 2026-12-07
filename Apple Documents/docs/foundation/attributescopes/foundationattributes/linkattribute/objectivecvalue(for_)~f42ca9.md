---
title: "objectiveCValue(for:)"
path: /documentation/foundation/attributescopes/foundationattributes/linkattribute/objectivecvalue(for:)
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/linkattribute/objectivecvalue(for:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# objectiveCValue(for:)

*Type Method*

Returns an object for a specified URL value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func objectiveCValue(for value: URL) throws -> NSObject
```

## Parameters

- `value`: A URL to produce an [`NSObject`](../../../../objectivec/nsobject-swift.class.md) from.

## Return Value

The object for the specified URL.

## See Also

### Accessing the Attribute Name and Value

- [`name`](name.md) — The name of the link attribute.
- [`value(for:)`](value(for_)~458305.md) — Returns the URL value of the specified object.
- [`AttributeScopes.FoundationAttributes.LinkAttribute.Value`](value.md) — The type of the link attribute’s value.
- [`AttributeScopes.FoundationAttributes.LinkAttribute.ObjectiveCValue`](objectivecvalue.md) — The type of the link attribute’s value when calling it from Objective-C.
