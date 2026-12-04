---
title: "input(before:)"
path: /documentation/foundation/discreteformatstyle/input(before:)
url: https://developer.apple.com/documentation/foundation/discreteformatstyle/input(before:)
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# input(before:)

*Instance Method*

The next input value before the given input.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func input(before input: Self.FormatInput) -> Self.FormatInput?
```

## Return Value

The next “smalller” input value that can be represented by [`FormatInput`](../formatstyle/formatinput.md) or an underlying representation the format style uses internally.

## Discussion

Use this function to determine if the return value provided by [`discreteInput(after:)`](discreteinput(after_)~b09d81.md) is precise enough for your use case for any input `y`:

```swift
guard let x = style.discreteInput(after: y) else {
    return
}

let z = style.input(before: x) ?? y
```

If the distance between `z` and `x` is too large for the precision you require, you may want to manually probe [`format(_:)`](../formatstyle/format(__)~201f7f.md) at a higher rate in that interval, as there is no guarantee for what the output will be in that interval.

## Default Implementations

### DiscreteFormatStyle Implementations

- [`input(before:)`](input(before_)-4vowu~c3ba58.md) — The next input value before the given input.
- [`input(before:)`](input(before_)-78v7r~24be3d.md) — The next input value before the given input.
- [`input(before:)`](input(before_)-7kuw0~a85305.md) — The next input value before the given input.
- [`input(before:)`](input(before_)-guib~2668b5.md) — The next input value before the given input.
