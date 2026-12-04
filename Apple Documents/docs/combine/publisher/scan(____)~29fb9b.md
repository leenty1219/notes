---
title: "scan(_:_:)"
path: /documentation/combine/publisher/scan(_:_:)
url: https://developer.apple.com/documentation/combine/publisher/scan(_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# scan(_:_:)

*Instance Method*

Transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func scan<T>(_ initialResult: T, _ nextPartialResult: @escaping (T, Self.Output) -> T) -> Publishers.Scan<Self, T>
```

## Parameters

- `initialResult`: The previous result returned by the `nextPartialResult` closure.
- `nextPartialResult`: A closure that takes as its arguments the previous value returned by the closure and the next element emitted from the upstream publisher.

## Return Value

A publisher that transforms elements by applying a closure that receives its previous return value and the next element from the upstream publisher.

## Discussion

Use [`scan(_:_:)`](scan(____)~29fb9b.md) to accumulate all previously-published values into a single value, which you then combine with each newly-published value.

The following example logs a running total of all values received from the sequence publisher.

```swift
let range = (0...5)
cancellable = range.publisher
    .scan(0) { return $0 + $1 }
    .sink { print ("\($0)", terminator: " ") }
 // Prints: "0 1 3 6 10 15 ".
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)-99evh~c25f95.md) — Transforms all elements from the upstream publisher with a provided closure.
- [`tryMap(_:)`](trymap(__)~008ea3.md) — Transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`mapError(_:)`](maperror(__)~758f7d.md) — Converts any failure from the upstream publisher into a new error.
- [`replaceNil(with:)`](replacenil(with_)~e6414f.md) — Replaces nil elements in the stream with the provided element.
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md) — Transforms elements from the upstream publisher by providing the current element to an error-throwing closure along with the last value returned by the closure.
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md) — Changes the failure type declared by the upstream publisher.
