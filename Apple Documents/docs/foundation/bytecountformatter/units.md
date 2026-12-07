---
title: "ByteCountFormatter.Units"
path: /documentation/foundation/bytecountformatter/units
url: https://developer.apple.com/documentation/foundation/bytecountformatter/units
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ByteCountFormatter.Units

*Structure*

Specifies the units appropriate for the formatter to display. Specifying any units explicitly causes just those units to be used in showing the number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Units
```

## Topics

### Constants

- [`useBytes`](units/usebytes.md) — Displays bytes in the formatter content.
- [`useKB`](units/usekb.md) — Displays kilobytes in the formatter content.
- [`useMB`](units/usemb.md) — Displays megabytes in the formatter content.
- [`useGB`](units/usegb.md) — Displays gigabytes in the formatter content.
- [`useTB`](units/usetb.md) — Displays terabytes in the formatter content.
- [`usePB`](units/usepb.md) — Displays petabyte in the formatter content.
- [`useEB`](units/useeb.md) — Displays exabytes in the formatter content.
- [`useZB`](units/usezb.md) — Displays zettabytes in the formatter content.
- [`useYBOrHigher`](units/useyborhigher.md) — Displays yottabytes in the formatter content.
- [`useAll`](units/useall.md) — Can use any unit in the formatter content.

### Initializers

- [`init(rawValue:)`](units/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`ByteCountFormatter.CountStyle`](countstyle-swift.enum.md) — Specifies display of file or storage byte counts. The display style is platform specific.
