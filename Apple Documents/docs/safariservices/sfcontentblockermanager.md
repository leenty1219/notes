---
title: "SFContentBlockerManager"
path: /documentation/safariservices/sfcontentblockermanager
url: https://developer.apple.com/documentation/safariservices/sfcontentblockermanager
kind: class
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.4+, macOS 10.12+, visionOS 1.0+"
---

# SFContentBlockerManager

*Class*

A class that your app uses to interact with a content blocker extension.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.4+, macOS 10.12+, visionOS 1.0+

```swift
class SFContentBlockerManager
```

## Overview

Use this class to determine the state of your content blocker and reload the content-blocking rules used by Safari.

## Topics

### Acting Based on the State of Your Content Blocker

- [`getStateOfContentBlocker(withIdentifier:completionHandler:)`](sfcontentblockermanager/getstateofcontentblocker(withidentifier_completionhandler_)~442617.md) — Determines the state of your content blocker.

### Reloading Your Content-Blocking Rules

- [`reloadContentBlocker(withIdentifier:completionHandler:)`](sfcontentblockermanager/reloadcontentblocker(withidentifier_completionhandler_)~441d14.md) — Tells Safari to reload the specified extension’s content-blocking rules.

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

## See Also

### Content blockers

- [Creating a content blocker](creating-a-content-blocker.md) — Create a content blocker for Safari in Xcode.
- [`SFContentBlockerState`](sfcontentblockerstate.md) — The state of a content blocker extension.
