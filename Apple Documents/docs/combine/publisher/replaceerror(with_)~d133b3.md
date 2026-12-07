---
title: "replaceError(with:)"
path: /documentation/combine/publisher/replaceerror(with:)
url: https://developer.apple.com/documentation/combine/publisher/replaceerror(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# replaceError(with:)

*Instance Method*

Replaces any errors in the stream with the provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func replaceError(with output: Self.Output) -> Publishers.ReplaceError<Self>
```

## Parameters

- `output`: An element to emit when the upstream publisher fails.

## Return Value

A publisher that replaces an error from the upstream publisher with the provided output element.

## Discussion

If the upstream publisher fails with an error, this publisher emits the provided element, then finishes normally.

In the example below, a publisher of strings fails with a `MyError` instance, which sends a failure completion downstream. The [`replaceError(with:)`](replaceerror(with_)~d133b3.md) operator handles the failure by publishing the string `(replacement element)` and completing normally.

```swift
struct MyError: Error {}
let fail = Fail<String, MyError>(error: MyError())
cancellable = fail
    .replaceError(with: "(replacement element)")
    .sink(
        receiveCompletion: { print ("\($0)") },
        receiveValue: { print ("\($0)", terminator: " ") }
    )

// Prints: "(replacement element) finished".
```

This [`replaceError(with:)`](replaceerror(with_)~d133b3.md) functionality is useful when you want to handle an error by sending a single replacement element and end the stream. Use [`catch(_:)`](catch(__)~691133.md) to recover from an error and provide a replacement publisher to continue providing elements to the downstream subscriber.

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md) — Republishes all elements that match a provided closure.
- [`tryFilter(_:)`](tryfilter(__)~02570b.md) — Republishes all elements that match a provided error-throwing closure.
- [`compactMap(_:)`](compactmap(__)~a27cf7.md) — Calls a closure with each received element and publishes any returned optional that has a value.
- [`tryCompactMap(_:)`](trycompactmap(__)~86953a.md) — Calls an error-throwing closure with each received element and publishes any returned optional that has a value.
- [`removeDuplicates()`](removeduplicates().md) — Publishes only elements that don’t match the previous element.
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided closure.
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md) — Publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md) — Replaces an empty stream with the provided element.
