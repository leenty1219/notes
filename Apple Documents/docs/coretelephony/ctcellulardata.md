---
title: "CTCellularData"
path: /documentation/coretelephony/ctcellulardata
url: https://developer.apple.com/documentation/coretelephony/ctcellulardata
kind: class
module: Core Telephony
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# CTCellularData

*Class*

An object indicating whether the app can access cellular data.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
class CTCellularData
```

## Overview

This property represents all access to cellular data. If the [`restrictedState`](ctcellulardata/restrictedstate.md) is [`CTCellularDataRestrictedState.restricted`](ctcellulardatarestrictedstate/restricted.md), the app cannot use the cellular network.

## Topics

### Determining the Cellular Data Restricted State

- [`restrictedState`](ctcellulardata/restrictedstate.md) — The current state of cellular data restrictions.
- [`CTCellularDataRestrictedState`](ctcellulardatarestrictedstate.md) — The possible states of the cellular data policy.

### Handling Policy Changes

- [`cellularDataRestrictionDidUpdateNotifier`](ctcellulardata/cellulardatarestrictiondidupdatenotifier.md) — A block that handles cellular data restriction state changes.
- [`CellularDataRestrictionDidUpdateNotifier`](cellulardatarestrictiondidupdatenotifier.md) — A block to provide updates on the app’s cellular data restriction state.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
