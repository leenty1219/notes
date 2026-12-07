---
title: "ProgressManager.Property"
path: /documentation/foundation/progressmanager/property
url: https://developer.apple.com/documentation/foundation/progressmanager/property
kind: protocol
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# ProgressManager.Property

*Protocol*

A type that conveys additional task-specific information on progress.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol Property : SendableMetatype
```

## Overview

The `Property` protocol defines custom properties that can be associated with progress tracking. These properties allow you to store and aggregate additional information alongside the standard progress metrics such as `totalCount` and `completedCount`.

## Topics

### Associated Types

- [`Summary`](property/summary.md) — The type used for aggregated summaries of this property.
- [`Value`](property/value.md) — The type used for individual values of this property.

### Type Properties

- [`defaultSummary`](property/defaultsummary.md) — The default summary value for this property type.
- [`defaultValue`](property/defaultvalue.md) — The default value to return when property is not set to a specific value.
- [`key`](property/key.md) — A unique identifier for this property type.

### Type Methods

- [`finalSummary(_:_:)`](property/finalsummary(____)~a2890f.md) — Determines how to handle summary data when a progress manager is deinitialized.
- [`merge(_:_:)`](property/merge(____)~458625.md) — Merges two summary values into a single combined summary.
- [`reduce(into:value:)`](property/reduce(into_value_)~a1441b.md) — Reduces a property value into an accumulating summary.

## Relationships

### Inherits From

- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`ProgressManager.Properties.CompletedByteCount`](properties/completedbytecount-swift.enum.md)
- [`ProgressManager.Properties.CompletedFileCount`](properties/completedfilecount-swift.enum.md)
- [`ProgressManager.Properties.EstimatedTimeRemaining`](properties/estimatedtimeremaining-swift.enum.md)
- [`ProgressManager.Properties.Throughput`](properties/throughput-swift.enum.md)
- [`ProgressManager.Properties.TotalByteCount`](properties/totalbytecount-swift.enum.md)
- [`ProgressManager.Properties.TotalFileCount`](properties/totalfilecount-swift.enum.md)
