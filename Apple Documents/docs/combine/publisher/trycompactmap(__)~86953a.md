---
title: "tryCompactMap(_:)"
path: /documentation/combine/publisher/trycompactmap(_:)
url: https://developer.apple.com/documentation/combine/publisher/trycompactmap(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryCompactMap(_:)

*Instance Method*

Calls an error-throwing closure with each received element and publishes any returned optional that has a value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryCompactMap<T>(_ transform: @escaping (Self.Output) throws -> T?) -> Publishers.TryCompactMap<Self, T>
```

## Parameters

- `transform`: An error-throwing closure that receives a value and returns an optional value.

## Return Value

Any non-`nil` optional results of calling the supplied closure.

## Discussion

Use [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) to remove `nil` elements from a publisher’s stream based on an error-throwing closure you provide. If the closure throws an error, the publisher cancels the upstream publisher and sends the thrown error to the downstream subscriber as a [`Failure`](failure.md).

The following example uses an array of numbers as the source for a collection-based publisher. A [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) operator consumes each integer from the publisher and uses a dictionary to transform the numbers from its Arabic to Roman numerals, as an optional [`String`](../../swift/string.md).

If the closure called by [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) fails to look up a Roman numeral, it returns the optional String `(unknown)`.

If the closure called by [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) determines the input is `0`, it throws an error. The [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) operator catches this error and stops publishing, sending a [`Subscribers.Completion.failure(_:)`](../subscribers/completion/failure(__)~c3e453.md) that wraps the error.

```swift
struct ParseError: Error {}
func romanNumeral(from: Int) throws -> String? {
    let romanNumeralDict: [Int : String] =
        [1: "I", 2: "II", 3: "III", 4: "IV", 5: "V"]
    guard from != 0 else { throw ParseError() }
    return romanNumeralDict[from]
}
let numbers = [6, 5, 4, 3, 2, 1, 0]
cancellable = numbers.publisher
    .tryCompactMap { try romanNumeral(from: $0) }
    .sink(
          receiveCompletion: { print ("\($0)") },
          receiveValue: { print ("\($0)", terminator: " ") }
     )

// Prints: "(Unknown) V IV III II I failure(ParseError())"
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md) — Republishes all elements that match a provided closure.
- [`tryFilter(_:)`](tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates()`](removeduplicates().md) — Publishes only elements that don’t match the previous element.
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) — Replaces an empty stream with the provided element.
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md) — Replaces any errors in the stream with the provided element.
