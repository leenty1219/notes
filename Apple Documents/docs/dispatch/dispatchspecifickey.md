---
title: "DispatchSpecificKey"
path: /documentation/dispatch/dispatchspecifickey
url: https://developer.apple.com/documentation/dispatch/dispatchspecifickey
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSpecificKey

*Class*

A key associated with a specific contextual value on a dispatch queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
final class DispatchSpecificKey<T>
```

## Overview

Access the value of a key using the [`setSpecific(key:value:)`](dispatchqueue/setspecific(key_value_)~68fe2d.md) and [`getSpecific(key:)`](dispatchqueue/getspecific(key_)-swift.method~6cc3fa.md) methods.

## Topics

### Creating a Key

- [`init()`](dispatchspecifickey/init().md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting and Setting Contextual Data

- [`setSpecific(key:value:)`](dispatchqueue/setspecific(key_value_)~68fe2d.md) — Sets the key/value data for the specified dispatch queue.
- [`getSpecific(key:)`](dispatchqueue/getspecific(key_)-swift.method~6cc3fa.md) — Returns the value for the key associated with this dispatch queue.
- [`getSpecific(key:)`](dispatchqueue/getspecific(key_)-swift.type.method~f658b2.md) — Returns the value for the key associated with the current execution context.
