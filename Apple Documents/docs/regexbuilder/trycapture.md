---
title: "TryCapture"
path: /documentation/regexbuilder/trycapture
url: https://developer.apple.com/documentation/regexbuilder/trycapture
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# TryCapture

*Structure*

A regex component that attempts to transform a matched substring, saving the result if successful and backtracking if the transformation fails.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct TryCapture<Output>
```

## Overview

You use a `TryCapture` component to capture part of a match as a transformed value, when a failure to transform should mean the regex continues matching, backtracking from that point if necessary.

The code below demonstrates using `TryCapture` to include a test that the `Double` value of a capture is over a limit. In the example, `regex` matches a dollar sign (`"$"`) followed by one or more digits, a period (`"."`), and then two additional digits, as long as that pattern appears at the end of the line. The `TryCapture` block wraps the digits and period, capturing that part of the match separately and passing it to its `transform` closure. That closure converts the captured portion of the match, converts it to a `Double`, and only returns a non-`nil` value if it is over the transaction limit.

```swift
let transactions = """
    CREDIT     109912311421    Payroll   $69.73
    CREDIT     105912031123    Travel   $121.54
    DEBIT      107733291022    Refund    $8.42
    """
let transactionLimit = 100.0

let regex = Regex {
    "$"
    TryCapture {
        OneOrMore(.digit)
        "."
        Repeat(.digit, count: 2)
    } transform: { str -> Double? in
        let value = Double(str)!
        if value > transactionLimit {
            return value
        }
        return nil
    }
    Anchor.endOfLine
}
```

When the `TryCapture` block’s `transform` closure processes the three different amounts in the list of transactions, it only returns a non-`nil` value for the $121.54 transaction. Even though the capture returns an optional `Double` value, the captured value is non-optional.

```swift
// The type of each match's output is `(Substring, Double)`.
for match in transactions.matches(of: regex) {
    print("Transaction amount: \(match.1)")
}
// Prints "Transaction amount: 121.54"
```

Throwing an error from a `transform` closure aborts matching and propagates the error out to the caller. If you want to capture the `nil` results of a failable transformation, instead of continuing a search, use [`Capture`](capture.md) instead of `TryCapture`.

## Topics

### Initializers

- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-2a4o2~bc1e02.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-2bjbf~d0ce44.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-41r67~524c3c.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-4kzw6~bac682.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-674ml~737d79.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-7tqt7~c3482b.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-88lf1~7f350e.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-89xrg~8b5510.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-8m89r~ee79f0.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-9p9ig~4287f5.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:as:transform:)`](trycapture/init(__as_transform_)-z449~febaef.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-18te8~01697b.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-1oiex~73d4d0.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-1q8tj~f7d5a9.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-2akes~51c2e5.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-2cmjm~10948f.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-2o3dd~0a05d7.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-35erc~f28544.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-49jj~e33421.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-4ctec~2ed4ba.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-4fb8m~7e3913.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-55y26~35afdd.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-5blap~27eeee.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-5f28q~002c67.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-5qk0r~6839d4.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-631wm~22d95e.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-7vgez~337b89.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-7w4kc~a4faf7.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-8d6xo~818454.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-8kgfm~80cf5c.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-951zx~f370b5.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-9oonc~e729ad.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(_:transform:)`](trycapture/init(__transform_)-t0lx~50dfc1.md) — Creates a capture for the given component, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-2nfnn~0ccd15.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-5tqfd~b2c82c.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-6vy4m~fbfa34.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-7di2q~537e51.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-7j2mj~352ccc.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-7pe1b~e8c468.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-85qkx~38099c.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-8byjf~1a5802.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-8xl17~4bcd28.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-b8x0~3b42b5.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.
- [`init(as:_:transform:)`](trycapture/init(as___transform_)-p58t~d0dd60.md) — Creates a capture for the given component using the specified reference, attempting to transform with the given closure.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RegexComponent`](../swift/regexcomponent.md) — A type that represents a regular expression.

## See Also

### Captures

- [`Capture`](capture.md) — A regex component that saves the matched substring, or a transformed result, for access in a regex match.
- [`Reference`](reference.md) — A reference to a captured portion of a regular expression.
