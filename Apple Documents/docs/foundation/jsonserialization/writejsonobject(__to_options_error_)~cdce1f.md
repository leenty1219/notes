---
title: "writeJSONObject(_:to:options:error:)"
path: /documentation/foundation/jsonserialization/writejsonobject(_:to:options:error:)
url: https://developer.apple.com/documentation/foundation/jsonserialization/writejsonobject(_:to:options:error:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# writeJSONObject(_:to:options:error:)

*Type Method*

Writes a given JSON object to a stream.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func writeJSONObject(_ obj: Any, to stream: OutputStream, options opt: JSONSerialization.WritingOptions = [], error: NSErrorPointer) -> Int
```

## Parameters

- `obj`: The object to write to `stream`.
- `stream`: The stream to which to write.

  The stream should be open and configured.
- `opt`: Options for writing the JSON data.

  See [`JSONSerialization.WritingOptions`](writingoptions.md) for possible values.
- `error`: If an error occurs, upon return contains an `NSError` object with code [`NSPropertyListWriteInvalidError`](../nspropertylistwriteinvaliderror-swift.var.md) that describes the problem.

## Return Value

The number of bytes written to the stream, or `0` if an error occurs.

## See Also

### Creating JSON Data

- [`data(withJSONObject:options:)`](data(withjsonobject_options_)~d34788.md) — Returns JSON data from a Foundation object.
- [`JSONSerialization.WritingOptions`](writingoptions.md) — Options for writing JSON data.
- [`isValidJSONObject(_:)`](isvalidjsonobject(__)~a9ed4b.md) — Returns a Boolean value that indicates whether the serializer can convert a given object to JSON data.
