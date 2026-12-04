---
title: "ValueAlignedChartScrollTargetBehavior"
path: /documentation/charts/valuealignedchartscrolltargetbehavior
url: https://developer.apple.com/documentation/charts/valuealignedchartscrolltargetbehavior
kind: struct
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# ValueAlignedChartScrollTargetBehavior

*Structure*

A scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct ValueAlignedChartScrollTargetBehavior
```

## Topics

### Initializers

- [`init(matching:majorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(matching_majoralignment_limitbehavior_)~83cab4.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`init(unit:majorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(unit_majoralignment_limitbehavior_)~a881f6.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`init(xMatching:yMatching:xMajorAlignment:yMajorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(xmatching_ymatching_xmajoralignment_ymajoralignment_limitbehavior_)~6fc790.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`init(xMatching:yUnit:xMajorAlignment:yMajorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(xmatching_yunit_xmajoralignment_ymajoralignment_limitbehavior_)~e64e3b.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`init(xUnit:yMatching:xMajorAlignment:yMajorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(xunit_ymatching_xmajoralignment_ymajoralignment_limitbehavior_)~7fb308.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.
- [`init(xUnit:yUnit:xMajorAlignment:yMajorAlignment:limitBehavior:)`](valuealignedchartscrolltargetbehavior/init(xunit_yunit_xmajoralignment_ymajoralignment_limitbehavior_)~a2bc6e.md) — Creates a scroll target behavior that aligns to values spaced at regular intervals along the scrollable axes.

## Relationships

### Conforms To

- [`ChartScrollTargetBehavior`](chartscrolltargetbehavior.md) — A type that configures the scroll behavior of charts.
- [`ScrollTargetBehavior`](../swiftui/scrolltargetbehavior.md) — A type that defines the scroll behavior of a scrollable view.

## See Also

### Supporting types

- [`MajorValueAlignment`](majorvaluealignment.md) — A type that defines how the valigned aligned chart scroll target behavior aligns to major values on swipe.
- [`ValueAlignedLimitBehavior`](valuealignedlimitbehavior.md) — A type that defines the amount of marks that can be scrolled at a time.
