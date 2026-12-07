---
title: "CTRunStatus"
path: /documentation/coretext/ctrunstatus
url: https://developer.apple.com/documentation/coretext/ctrunstatus
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTRunStatus

*Structure*

A bitfield that represents the disposition of the run.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTRunStatus
```

## Overview

The [`CTRunGetStatus(_:)`](ctrungetstatus(__)~c2cb73.md) function passes back this bitfield to indicate the disposition of the run.

## Topics

### Constants

- [`rightToLeft`](ctrunstatus/righttoleft.md) — The run proceeds from right to left.
- [`nonMonotonic`](ctrunstatus/nonmonotonic.md) — The run isn’t in strictly increasing or decreasing order.
- [`hasNonIdentityMatrix`](ctrunstatus/hasnonidentitymatrix.md) — The run requires a specific text matrix to be set in the current Core Graphics context for proper drawing.

### Initializers

- [`init(rawValue:)`](ctrunstatus/init(rawvalue_)~856649.md) — Creates a run status structure with the specified raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
