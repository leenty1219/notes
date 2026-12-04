---
title: "NSKeyValueObservingCustomization"
path: /documentation/foundation/nskeyvalueobservingcustomization
url: https://developer.apple.com/documentation/foundation/nskeyvalueobservingcustomization
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyValueObservingCustomization

*Protocol*

Conforming to NSKeyValueObservingCustomization is not required to use Key-Value Observing. Provide an implementation of these functions if you need to disable auto-notifying for a key, or add dependent keys

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSKeyValueObservingCustomization : NSObjectProtocol
```

## Topics

### Type Methods

- [`automaticallyNotifiesObservers(for:)`](nskeyvalueobservingcustomization/automaticallynotifiesobservers(for_)~c64ae6.md)
- [`keyPathsAffectingValue(for:)`](nskeyvalueobservingcustomization/keypathsaffectingvalue(for_)~0bd7fc.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Protocols

- [`DiscreteFormatStyle`](discreteformatstyle.md) — A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.
