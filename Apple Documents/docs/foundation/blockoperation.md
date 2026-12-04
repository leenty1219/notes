---
title: "BlockOperation"
path: /documentation/foundation/blockoperation
url: https://developer.apple.com/documentation/foundation/blockoperation
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# BlockOperation

*Class*

An operation that manages the concurrent execution of one or more blocks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class BlockOperation
```

## Overview

The [`BlockOperation`](blockoperation.md) class is a concrete subclass of [`Operation`](operation.md) that manages the concurrent execution of one or more blocks. You can use this object to execute several blocks at once without having to create separate operation objects for each. When executing more than one block, the operation itself is considered finished only when all blocks have finished executing.

Blocks added to a block operation are dispatched with default priority to an appropriate work queue. The blocks themselves should not make any assumptions about the configuration of their execution environment.

For more information about blocks, see [Blocks Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Blocks/Articles/00_Introduction.html#//apple_ref/doc/uid/TP40007502).

## Topics

### Managing the Blocks in the Operation

- [`init(block:)`](blockoperation/init(block_)~91af9b.md) — Creates and returns an `NSBlockOperation` object and adds the specified block to it.
- [`addExecutionBlock(_:)`](blockoperation/addexecutionblock(__)~ff7f05.md) — Adds the specified block to the receiver’s list of blocks to perform.
- [`executionBlocks`](blockoperation/executionblocks.md) — The blocks associated with the receiver.

## Relationships

### Inherits From

- [`Operation`](operation.md) — An abstract class that represents the code and data associated with a single task.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Operations

- [`OperationQueue`](operationqueue.md) — A queue that regulates the execution of operations.
- [`Operation`](operation.md) — An abstract class that represents the code and data associated with a single task.
