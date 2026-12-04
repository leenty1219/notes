---
title: "replaceNil(with:)"
path: /documentation/combine/publisher/replacenil(with:)
url: https://developer.apple.com/documentation/combine/publisher/replacenil(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# replaceNil(with:)

*Instance Method*

Replaces nil elements in the stream with the provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func replaceNil<T>(with output: T) -> Publishers.Map<Self, T> where Self.Output == T?
```

## Parameters

- `output`: The element to use when replacing `nil`.

## Return Value

A publisher that replaces `nil` elements from the upstream publisher with the provided element.

## Discussion

The [`replaceNil(with:)`](replacenil(with_)~e6414f.md) operator enables replacement of `nil` values in a stream with a substitute value. In the example below, a collection publisher contains a nil value. The [`replaceNil(with:)`](replacenil(with_)~e6414f.md) operator replaces this with `0.0`.

```swift
let numbers: [Double?] = [1.0, 2.0, nil, 3.0]
numbers.publisher
    .replaceNil(with: 0.0)
    .sink { print("\($0)", terminator: " ") }

// Prints: "Optional(1.0) Optional(2.0) Optional(0.0) Optional(3.0)"
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)-99evh~c25f95.md) — Transforms all elements from the upstream publisher with a provided closure.
- [`tryMap(_:)`](trymap(__)~008ea3.md) — Transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`mapError(_:)`](maperror(__)~758f7d.md) — Converts any failure from the upstream publisher into a new error.
- [`scan(_:_:)`](scan(____)~29fb9b.md) — Transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md) — Transforms elements from the upstream publisher by providing the current element to an error-throwing closure along with the last value returned by the closure.
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md) — Changes the failure type declared by the upstream publisher.
