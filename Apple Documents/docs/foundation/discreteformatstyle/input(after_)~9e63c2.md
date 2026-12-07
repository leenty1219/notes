---
title: "input(after:)"
path: /documentation/foundation/discreteformatstyle/input(after:)
url: https://developer.apple.com/documentation/foundation/discreteformatstyle/input(after:)
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# input(after:)

*Instance Method*

The next input value after the given input.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func input(after input: Self.FormatInput) -> Self.FormatInput?
```

## Return Value

The next “greater” input value that can be represented by [`FormatInput`](../formatstyle/formatinput.md) or an underlying representation the format style uses internally.

## Discussion

Use this function to determine if the return value provided by [`discreteInput(before:)`](discreteinput(before_)~a3ed86.md) is precise enough for your use case for any input `y`:

```swift
guard let x = style.discreteInput(before: y) else {
    return
}

let z = style.input(after: x) ?? y
```

If the distance between `x` and `z` is too large for the precision you require, you may want to manually probe [`format(_:)`](../formatstyle/format(__)~201f7f.md) at a higher rate in that interval, as there is no guarantee for what the output will be in that interval.

## Default Implementations

### DiscreteFormatStyle Implementations

- [`input(after:)`](input(after_)-3nkyz~2b9c49.md) — The next input value after the given input.
- [`input(after:)`](input(after_)-4op7c~f62f69.md) — The next input value after the given input.
- [`input(after:)`](input(after_)-8exd1~499b4e.md) — The next input value after the given input.
- [`input(after:)`](input(after_)-9h7f8~fc36b6.md) — The next input value after the given input.
