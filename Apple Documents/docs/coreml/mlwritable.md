---
title: "MLWritable"
path: /documentation/coreml/mlwritable
url: https://developer.apple.com/documentation/coreml/mlwritable
kind: protocol
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLWritable

*Protocol*

A set of methods that saves a machine learning type to the file system.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol MLWritable : NSObjectProtocol
```

## Overview

You use [`MLWritable`](mlwritable.md) to save any [`MLModel`](mlmodel.md) instance that adopts the protocol to the file system.

## Topics

### Saving to a file

- [`write(to:)`](mlwritable/write(to_)~d457d8.md) — Exports a machine learning file to the file system.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Saving an updated model

- [`model`](mlupdatecontext/model.md) — The underlying Core ML model stored in memory.
