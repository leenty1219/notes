---
title: "isValidJSONObject(_:)"
path: /documentation/foundation/jsonserialization/isvalidjsonobject(_:)
url: https://developer.apple.com/documentation/foundation/jsonserialization/isvalidjsonobject(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isValidJSONObject(_:)

*Type Method*

Returns a Boolean value that indicates whether the serializer can convert a given object to JSON data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func isValidJSONObject(_ obj: Any) -> Bool
```

## Parameters

- `obj`: The object to test.

## Return Value

`true` if `obj` can be converted to JSON data; otherwise, `false`.

## See Also

### Creating JSON Data

- [`data(withJSONObject:options:)`](data(withjsonobject_options_)~d34788.md) — Returns JSON data from a Foundation object.
- [`writeJSONObject(_:to:options:error:)`](writejsonobject(__to_options_error_)~cdce1f.md) — Writes a given JSON object to a stream.
- [`JSONSerialization.WritingOptions`](writingoptions.md) — Options for writing JSON data.
