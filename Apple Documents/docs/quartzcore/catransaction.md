---
title: "CATransaction"
path: /documentation/quartzcore/catransaction
url: https://developer.apple.com/documentation/quartzcore/catransaction
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransaction

*Class*

A mechanism for grouping multiple layer-tree operations into atomic updates to the render tree.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CATransaction
```

## Overview

`CATransaction` is the Core Animation mechanism for batching multiple layer-tree operations into atomic updates to the render tree. Every modification to a layer tree must be part of a transaction. Nested transactions are supported.

Core Animation supports two types of transactions: *implicit* transactions and *explicit* transactions. Implicit transactions are created automatically when the layer tree is modified by a thread without an active transaction and are committed automatically when the thread’s runloop next iterates. Explicit transactions occur when the the application sends the [`CATransaction`](catransaction.md) class a [`begin()`](catransaction/begin().md) message before modifying the layer tree, and a [`commit()`](catransaction/commit().md) message afterwards.

[`CATransaction`](catransaction.md) allows you to override default animation properties that are set for animatable properties. You can customize duration, timing function, whether changes to properties trigger animations, and provide a handler that informs you when all animations from the transaction group are completed.

During a transaction you can temporarily acquire a recursive spin lock for managing property atomicity.

[`CATransaction`](catransaction.md) supports nested transactions. The following code shows how you can fade out a layer (named `transitioningLayer`) over a 2 second duration while scaling it to three times its original size. The scale animation is within a nested transaction with its own duration of 1 second. After the outer transaction completes, a completion block removes `transitioningLayer` from its parent layer.

```swift
let transitioningLayer = CALayer()
     
// Outer transaction animates `opacity` to 0 over 2 seconds
CATransaction.begin()
CATransaction.setAnimationDuration(2)
CATransaction.setCompletionBlock {
    transitioningLayer.removeFromSuperlayer()
}
    
transitioningLayer.opacity = 0
     
// Inner transaction animates scale to (3, 3, 3) over 1 second
CATransaction.begin()
CATransaction.setAnimationDuration(1)
     
transitioningLayer.transform = CATransform3DMakeScale(3, 3, 3)
     
CATransaction.commit() // Commits inner transaction
CATransaction.commit() // Commits outer transaction
```

## Topics

### Creating and Committing Transactions

- [`begin()`](catransaction/begin().md) — Begin a new transaction for the current thread.
- [`commit()`](catransaction/commit().md) — Commit all changes made during the current transaction.
- [`flush()`](catransaction/flush().md) — Flushes any extant implicit transaction.

### Overriding Animation Duration and Timing

- [`animationDuration()`](catransaction/animationduration().md) — Returns the animation duration used by all animations within this transaction group.
- [`setAnimationDuration(_:)`](catransaction/setanimationduration(__)~23f972.md) — Sets the animation duration used by all animations within this transaction group.
- [`animationTimingFunction()`](catransaction/animationtimingfunction().md) — Returns the timing function used for all animations within this transaction group.
- [`setAnimationTimingFunction(_:)`](catransaction/setanimationtimingfunction(__)~8e1797.md) — Sets the timing function used for all animations within this transaction group.

### Temporarily Disabling Property Animations

- [`disableActions()`](catransaction/disableactions().md) — Returns whether actions triggered as a result of property changes made within this transaction group are suppressed.
- [`setDisableActions(_:)`](catransaction/setdisableactions(__)~b1dbc5.md) — Sets whether actions triggered as a result of property changes made within this transaction group are suppressed.

### Getting and Setting Completion Block Objects

- [`completionBlock()`](catransaction/completionblock().md) — Returns the completion block object.
- [`setCompletionBlock(_:)`](catransaction/setcompletionblock(__)~f3004d.md) — Sets the completion block object.

### Managing Concurrency

- [`lock()`](catransaction/lock().md) — Attempts to acquire a recursive spin-lock lock, ensuring that returned layer values are valid until unlocked.
- [`unlock()`](catransaction/unlock().md) — Relinquishes a previously acquired transaction lock.

### Getting and Setting Transaction Properties

- [`setValue(_:forKey:)`](catransaction/setvalue(__forkey_)~d0d7c8.md) — Sets the arbitrary keyed-data for the specified key.
- [`value(forKey:)`](catransaction/value(forkey_)~1e7783.md) — Returns the arbitrary keyed-data specified by the given key.

### Constants

- [Transaction properties](transaction-properties.md) — These constants define the property keys used by [`value(forKey:)`](catransaction/value(forkey_)~1e7783.md) and [`setValue(_:forKey:)`](catransaction/setvalue(__forkey_)~d0d7c8.md).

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

### Animation Groups

- [`CAAnimationGroup`](caanimationgroup.md) — An object that allows multiple animations to be grouped and run concurrently.
