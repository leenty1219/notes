---
title: "data(withJSONObject:options:)"
path: /documentation/foundation/jsonserialization/data(withjsonobject:options:)
url: https://developer.apple.com/documentation/foundation/jsonserialization/data(withjsonobject:options:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# data(withJSONObject:options:)

*Type Method*

Returns JSON data from a Foundation object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func data(withJSONObject obj: Any, options opt: JSONSerialization.WritingOptions = []) throws -> Data
```

## Parameters

- `obj`: The object from which to generate JSON data. Must not be `nil`.
- `opt`: Options for creating the JSON data.

  See [`JSONSerialization.WritingOptions`](writingoptions.md) for possible values.

## Return Value

JSON data for `obj`, or `nil` if an internal error occurs. The resulting data is encoded in UTF-8.

## Discussion

If `obj` can’t produce valid JSON, [`JSONSerialization`](../jsonserialization.md) throws an exception. This exception occurs prior to parsing and represents a programming error, not an internal error. Before calling this method, you should check whether the input can produce valid JSON by using [`isValidJSONObject(_:)`](isvalidjsonobject(__)~a9ed4b.md).

Setting the [`prettyPrinted`](writingoptions/prettyprinted.md) option generates JSON with white space designed to make the output more readable. If this option isn’t set, [`JSONSerialization`](../jsonserialization.md) generates the most compact possible JSON.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Creating JSON Data

- [`writeJSONObject(_:to:options:error:)`](writejsonobject(__to_options_error_)~cdce1f.md) — Writes a given JSON object to a stream.
- [`JSONSerialization.WritingOptions`](writingoptions.md) — Options for writing JSON data.
- [`isValidJSONObject(_:)`](isvalidjsonobject(__)~a9ed4b.md) — Returns a Boolean value that indicates whether the serializer can convert a given object to JSON data.
