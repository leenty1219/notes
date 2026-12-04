---
title: "ChartScrollTargetBehavior"
path: /documentation/charts/chartscrolltargetbehavior
url: https://developer.apple.com/documentation/charts/chartscrolltargetbehavior
kind: protocol
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# ChartScrollTargetBehavior

*Protocol*

A type that configures the scroll behavior of charts.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
protocol ChartScrollTargetBehavior : ScrollTargetBehavior
```

## Topics

### Supporting types

- [`MajorValueAlignment`](majorvaluealignment.md) — A type that defines how the valigned aligned chart scroll target behavior aligns to major values on swipe.
- [`ValueAlignedLimitBehavior`](valuealignedlimitbehavior.md) — A type that defines the amount of marks that can be scrolled at a time.
- [`ValueAlignedChartScrollTargetBehavior`](valuealignedchartscrolltargetbehavior.md) — A scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.

### Instance Methods

- [`updateTarget(_:context:)`](chartscrolltargetbehavior/updatetarget(__context_)~e30608.md)

### Type Methods

- [`valueAligned(matching:majorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(matching_majoralignment_limitbehavior_)~0a1296.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`valueAligned(unit:majorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(unit_majoralignment_limitbehavior_)~23951c.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`valueAligned(xMatching:yMatching:xMajorAlignment:yMajorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(xmatching_ymatching_xmajoralignment_ymajoralignment_limitbehavior_)~7d6519.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`valueAligned(xMatching:yUnit:xMajorAlignment:yMajorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(xmatching_yunit_xmajoralignment_ymajoralignment_limitbehavior_)~5d2a2a.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`valueAligned(xUnit:yMatching:xMajorAlignment:yMajorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(xunit_ymatching_xmajoralignment_ymajoralignment_limitbehavior_)~5c4981.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`valueAligned(xUnit:yUnit:xMajorAlignment:yMajorAlignment:limitBehavior:)`](chartscrolltargetbehavior/valuealigned(xunit_yunit_xmajoralignment_ymajoralignment_limitbehavior_)~997264.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.

### Default Implementations

- [ScrollTargetBehavior Implementations](chartscrolltargetbehavior/scrolltargetbehavior-implementations.md)

## Relationships

### Inherits From

- [`ScrollTargetBehavior`](../swiftui/scrolltargetbehavior.md) — A type that defines the scroll behavior of a scrollable view.

### Conforming Types

- [`ValueAlignedChartScrollTargetBehavior`](valuealignedchartscrolltargetbehavior.md) — A scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.

## See Also

### Scrolling

- [`ChartScrollTargetBehaviorContext`](chartscrolltargetbehaviorcontext.md) — Contextual information that you can use to determine how to best adjust how charts scroll.
