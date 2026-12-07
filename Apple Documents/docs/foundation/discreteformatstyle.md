---
title: "DiscreteFormatStyle"
path: /documentation/foundation/discreteformatstyle
url: https://developer.apple.com/documentation/foundation/discreteformatstyle
kind: protocol
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# DiscreteFormatStyle

*Protocol*

A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
protocol DiscreteFormatStyle<FormatInput, FormatOutput> : FormatStyle
```

## Overview

Use this protocol to keep displays up to date if input changes continuously, or to iterate over all possible outputs of a [`FormatStyle`](formatstyle.md) by obtaining the next discrete input in either direction from [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) or [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md).

## Ordering of Inputs

The ordering over [`FormatInput`](formatstyle/formatinput.md) defined by [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) / [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md) must be consistent between the two functions. If [`FormatInput`](formatstyle/formatinput.md) conforms to the `Comparable` protocol, the format style’s ordering *should* be consistent with the canonical ordering defined via the `Comparable` conformance, i.e. it should hold that `discreteInput(before: x)! < x < discreteInput(after: x)!` where discrete inputs are not nil.

## Stepping through Discrete Input/Output Pairs

One use case of this protocol is enumerating all discrete inputs of a format style and their respective outputs.

While the [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) and [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md) functions are the right tool for that, they do not give a guarantee that their respective return values actually produce an output that is different from the output produced by formatting the `input` value used when calling [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) / [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md), they only provide a value that produces a different output for *most* inputs. E.g. when formatting a floating point value as an integer, we can get the next discrete input after `x` by calculating `floor(x + 1)`. However, when rounding toward zero, the whole interval (-1;1) formats as zero. It would be ok for a discrete format style to ignore that edge case and return `0` for the [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md) a negative value greater than `-1`. Therefore, to enumerate all discrete input/output pairs, adjacent outputs must be deduplicated in order to guarantee no adjacent outputs are the same.

The following example produces all discrete input/output pairs for inputs in a given `range` making sure adjacent outputs are unequal:

```swift
extension DiscreteFormatStyle
    where FormatInput : Comparable, FormatOutput : Equatable
{
        func enumerated(
        in range: ClosedRange<FormatInput>
    ) -> [(input: FormatInput, output: FormatOutput)] {
        var input = range.lowerBound
        var output = format(input)

        var pairs = [(input: FormatInput, output: FormatOutput)]()
        pairs.append((input, output))

        // get the next discretization bound
        while let nextInput = discreteInput(after: input),
              // check that it is still in the requested `range`
              nextInput <= range.upperBound {
            // get the respective formatted output
            let nextOutput = format(nextInput)
            // deduplicate based on the formatted output
            if nextOutput != output {
                pairs.append((nextInput, nextOutput))
            }
                input = nextInput
            output = nextOutput
        }

        return pairs
    }
}
```

## Imperfect Discretization Boundaries

In some scenarios, a format style cannot provide precise discretization boundaries in a performant manner. In those cases it must override [`input(before:)`](discreteformatstyle/input(before_)~a83967.md) and [`input(after:)`](discreteformatstyle/input(after_)~9e63c2.md) to reflect that. For any discretization boundary `x` returned by either [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) or [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md) based on the original input `y`, all values representable in the [`FormatInput`](formatstyle/formatinput.md)strictly  between `x` and the return value of `input(after: x)` or `input(before: x)`, respectively, are not guaranteed to produce the same formatted output as `y`.

The following schematic shows an overview of the guarantees given by the protocol:

```
xB = discreteInput(before: y)       y      xA = discreteInput(after: y)
      |                             |                             |
<-----+---+-------------------------+-------------------------+---+--->
          |                                                   |
 zB = input(after: xB)                          zA = input(before: xA)
```

- the formatted output for everything in `zB...zA` (including bounds) is **guaranteed** to be equal to `format(y)`
- the formatted output for `xB` and lower is **most likely** different from `format(y)`
- the formatted output for `xA` and higher is **most likely** different from `format(y)`
- the  formatted output between `xB` and `zB`, as well as `zA` and `xA` (excluding bounds) cannot be predicted

## Topics

### Instance Methods

- [`discreteInput(after:)`](discreteformatstyle/discreteinput(after_)~b09d81.md) — The next discretization boundary after the given input.
- [`discreteInput(before:)`](discreteformatstyle/discreteinput(before_)~a3ed86.md) — The next discretization boundary before the given input.
- [`input(after:)`](discreteformatstyle/input(after_)~9e63c2.md) — The next input value after the given input.
- [`input(before:)`](discreteformatstyle/input(before_)~a83967.md) — The next input value before the given input.

## Relationships

### Inherits From

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

### Conforming Types

- [`Date.AnchoredRelativeFormatStyle`](date/anchoredrelativeformatstyle.md) — A relative format style that is detached from the system time, and instead formats an anchor date relative to the format input.
- [`Date.ComponentsFormatStyle`](date/componentsformatstyle.md) — A style for formatting a date interval in terms of specific date components.
- [`Date.FormatStyle`](date/formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.FormatStyle.Attributed`](date/formatstyle/attributed-swift.struct.md) — The type preserving attributed variant of this style.
- [`Date.VerbatimFormatStyle`](date/verbatimformatstyle.md) — A style that formats a date with an explicitly-specified style.
- [`Date.VerbatimFormatStyle.Attributed`](date/verbatimformatstyle/attributed-swift.struct.md) — The type preserving attributed variant of this style.

## See Also

### Protocols

- [`NSKeyValueObservingCustomization`](nskeyvalueobservingcustomization.md) — Conforming to NSKeyValueObservingCustomization is not required to use Key-Value Observing. Provide an implementation of these functions if you need to disable auto-notifying for a key, or add dependent keys
