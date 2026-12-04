---
title: "NSObject.KeyValueObservingPublisher"
path: /documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/keyvalueobservingpublisher
kind: struct
module: Objective-C Runtime
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# NSObject.KeyValueObservingPublisher

*Structure*

A Combine publisher that produces a new element whenever the observed value changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
struct KeyValueObservingPublisher<Subject, Value> where Subject : NSObject
```

## Overview

Use this publisher to integrate a property that’s compliant with key-value observing into a Combine publishing chain. You can create a publisher of this type with the [`NSObject`](../nsobject-swift.class.md) instance method `publisher(for:options:)`, passing in the key path and a set of [`NSKeyValueObservingOptions`](../../foundation/nskeyvalueobservingoptions.md).

## Topics

### Creating a KVO Publisher

- [`init(object:keyPath:options:)`](keyvalueobservingpublisher/init(object_keypath_options_)~e5ab1f.md) — Creates a key-value observing publisher for the given combination of object and key path, using publishing behavior options you provide.

### Inspecting KVO Publisher Properties

- [`object`](keyvalueobservingpublisher/object.md) — The object that contains the property to publish.
- [`keyPath`](keyvalueobservingpublisher/keypath.md) — The key path, relative to the object receiving this message, of the property to publish.
- [`options`](keyvalueobservingpublisher/options.md) — Options that determine which elements the publisher produces.

### Instance Methods

- [`didChange()`](keyvalueobservingpublisher/didchange().md) — Returns a publisher that emits values when a KVO-compliant property changes.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Publisher`](../../combine/publisher.md) — Declares that a type can transmit a sequence of values over time.
