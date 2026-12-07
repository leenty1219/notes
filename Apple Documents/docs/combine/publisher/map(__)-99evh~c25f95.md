---
title: "map(_:)"
path: /documentation/combine/publisher/map(_:)-99evh
url: https://developer.apple.com/documentation/combine/publisher/map(_:)-99evh
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# map(_:)

*Instance Method*

Transforms all elements from the upstream publisher with a provided closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func map<T>(_ transform: @escaping (Self.Output) -> T) -> Publishers.Map<Self, T>
```

## Parameters

- `transform`: A closure that takes one element as its parameter and returns a new element.

## Return Value

A publisher that uses the provided closure to map elements from the upstream publisher to new elements that it then publishes.

## Mentioned in

- [Receiving and Handling Events with Combine](../receiving-and-handling-events-with-combine.md)

## Discussion

Combine’s [`map(_:)`](map(__)-99evh~c25f95.md) operator performs a function similar to that of [`map(_:)`](../../swift/sequence/map(__)~d86dda.md) in the Swift standard library: it uses a closure to transform each element it receives from the upstream publisher. You use [`map(_:)`](map(__)-99evh~c25f95.md) to transform from one kind of element to another.

The following example uses an array of numbers as the source for a collection based publisher. A [`map(_:)`](map(__)-99evh~c25f95.md) operator consumes each integer from the publisher and uses a dictionary to transform it from its Arabic numeral to a Roman equivalent, as a [`String`](../../swift/string.md). If the [`map(_:)`](map(__)-99evh~c25f95.md)’s closure fails to look up a Roman numeral, it returns the string `(unknown)`.

```swift
let numbers = [5, 4, 3, 2, 1, 0]
let romanNumeralDict: [Int : String] =
   [1:"I", 2:"II", 3:"III", 4:"IV", 5:"V"]
cancellable = numbers.publisher
    .map { romanNumeralDict[$0] ?? "(unknown)" }
    .sink { print("\($0)", terminator: " ") }

// Prints: "V IV III II I (unknown)"
```

If your closure can throw an error, use Combine’s [`tryMap(_:)`](trymap(__)~008ea3.md) operator instead.

## See Also

### Mapping elements

- [`tryMap(_:)`](trymap(__)~008ea3.md) — Transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`mapError(_:)`](maperror(__)~758f7d.md) — Converts any failure from the upstream publisher into a new error.
- [`replaceNil(with:)`](replacenil(with_)~e6414f.md) — Replaces nil elements in the stream with the provided element.
- [`scan(_:_:)`](scan(____)~29fb9b.md) — Transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md) — Transforms elements from the upstream publisher by providing the current element to an error-throwing closure along with the last value returned by the closure.
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md) — Changes the failure type declared by the upstream publisher.
