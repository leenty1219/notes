---
title: "Capture"
path: /documentation/regexbuilder/capture
url: https://developer.apple.com/documentation/regexbuilder/capture
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# Capture

*Structure*

A regex component that saves the matched substring, or a transformed result, for access in a regex match.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct Capture<Output>
```

## Overview

Use a `Capture` component to capture one part of a regex to access separately after matching. In the example below, `regex` matches a dollar sign (`"$"`) followed by one or more digits, a period (`"."`), and then two additional digits, as long as that pattern appears at the end of the line. Because the `Capture` block wraps the digits and period, that part of the match is captured separately.

```swift
let transactions = """
    CREDIT     109912311421    Payroll   $69.73
    CREDIT     105912031123    Travel   $121.54
    DEBIT      107733291022    Refund    $8.42
    """

let regex = Regex {
    "$"
    Capture {
      OneOrMore(.digit)
      "."
      Repeat(.digit, count: 2)
    }
    Anchor.endOfLine
}

// The type of each match's output is `(Substring, Substring)`.
for match in transactions.matches(of: regex) {
    print("Transaction amount: \(match.1)")
}
// Prints "Transaction amount: 69.73"
// Prints "Transaction amount: 121.54"
// Prints "Transaction amount: 8.42"
```

Each `Capture` block increases the number of components in the regex’s output type. In the example above, the capture type of each match is `(Substring, Substring)`.

By providing a transform function to the `Capture` block, you can change the type of the captured value from `Substring` to the result of the transform. This example declares `doubleValueRegex`, which converts the captured amount to a `Double`:

```swift
let doubleValueRegex = Regex {
    "$"
    Capture {
        OneOrMore(.digit)
        "."
        Repeat(.digit, count: 2)
    } transform: { Double($0)! }
    Anchor.endOfLine
}

// The type of each match's output is `(Substring, Double)`.
for match in transactions.matches(of: doubleValueRegex) {
    if match.1 >= 100.0 {
        print("Large amount: \(match.1)")
    }
}
// Prints "Large amount: 121.54"
```

Throwing an error from a `transform` closure aborts matching and propagates the error out to the caller. If you instead want to use a failable transformation, where a `nil` result participates in matching, use [`TryCapture`](trycapture.md) instead of `Capture`.

## Topics

### Initializers

- [`init(_:)`](capture/init(__)-1tmsz~adca41.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-2f52u~506131.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-3fgv4~373b27.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-3iklm~c36466.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-3o4p2~826ce8.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-46rdv~e74ddc.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-4guoe~e73547.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-53k6l~04b80d.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-5wvbp~33043c.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-6972d~b24358.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-6gd4p~bb928f.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-6w2zh~16d2dd.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-751s0~bb5810.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-7adb5~cbb94e.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-7gbb2~eacb2e.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-7o3nk~cb6d09.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-8e156~c48ab4.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-8hde2~ab33fb.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-9a7se~fe60b6.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-9u8yf~84d792.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-dm5i~b9ce10.md) — Creates a capture for the given component.
- [`init(_:)`](capture/init(__)-zp0c~68507c.md) — Creates a capture for the given component.
- [`init(_:as:)`](capture/init(__as_)-1ugzr~666956.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-25etj~adf838.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-3466q~488961.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-5mhxe~1acf75.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-5xnic~e65922.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-6w075~782310.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-7rcvh~6c953c.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-82c2j~8a8e75.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-8zsdh~8ba319.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-9f35e~fe630a.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:)`](capture/init(__as_)-sg1w~a2fd58.md) — Creates a capture for the given component using the specified reference.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-14ci9~73d92c.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-1k7ca~530838.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-2h2hm~7f5ae2.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-50rsk~c849c8.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-57wgq~016e40.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-7pm1~79702a.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-8qyac~471364.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-8yapk~e60783.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-9j2it~11b0ba.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-i2lv~25e3ff.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:as:transform:)`](capture/init(__as_transform_)-kflo~57987d.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-186es~073aa2.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-18ik6~c4ba4c.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-1kfgs~dc37a9.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-1ns5b~b81997.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-1t85c~58aa8e.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-1vbtc~7ea9e5.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-2fsxr~0ff981.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-36nfu~5f9bd8.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-36y0i~21dab1.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-4bhm9~c341c8.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-54rby~e1ec8a.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-58e84~24e407.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-5loer~63445f.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-5nqht~ab0b7c.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-5qnr~81dec8.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-69jbe~855d14.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-6u44c~96c56f.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-7ndmv~7e57a6.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-8l6vq~8bf581.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-98vy5~43bde1.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-9yayx~87eb33.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(_:transform:)`](capture/init(__transform_)-qygd~34dea4.md) — Creates a capture for the given component, transforming with the given closure.
- [`init(as:_:)`](capture/init(as___)-3d6el~332896.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-3vlcx~936933.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-4l8eh~8237fb.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-51as9~c90ad5.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-56h1c~f6bac1.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-6esnr~bf237d.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-7fs07~233b18.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-7rh88~00bf18.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-8s7ds~158c3e.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-9isum~e18154.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:)`](capture/init(as___)-9y6av~80c64a.md) — Creates a capture for the given component using the specified reference.
- [`init(as:_:transform:)`](capture/init(as___transform_)-15sg2~9f55fc.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-1cz24~a86c84.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-1e5w2~72bb1c.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-4elzn~ae692c.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-617oo~c2e4d3.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-68hzv~1d7be2.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-6h4i~c5eea6.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-6tdp8~357983.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-82pi~9c0eee.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-c8qs~242f2c.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.
- [`init(as:_:transform:)`](capture/init(as___transform_)-jvkx~fc00ef.md) — Creates a capture for the given component using the specified reference, transforming with the given closure.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RegexComponent`](../swift/regexcomponent.md) — A type that represents a regular expression.

## See Also

### Captures

- [`TryCapture`](trycapture.md) — A regex component that attempts to transform a matched substring, saving the result if successful and backtracking if the transformation fails.
- [`Reference`](reference.md) — A reference to a captured portion of a regular expression.
