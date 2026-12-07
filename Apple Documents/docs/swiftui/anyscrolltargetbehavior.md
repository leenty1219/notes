---
title: "AnyScrollTargetBehavior"
path: /documentation/swiftui/anyscrolltargetbehavior
url: https://developer.apple.com/documentation/swiftui/anyscrolltargetbehavior
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AnyScrollTargetBehavior

*Structure*

A type-erased scroll target behavior.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@frozen struct AnyScrollTargetBehavior
```

## Overview

Provide this to the [`scrollTargetBehavior(_:)`](view/scrolltargetbehavior(__)~b68cd3.md) modifier. When the underlying behavior changes, the scroll view to which this behavior applies will be updated.

Use this to dynamically control the scroll target behavior at runtime. For example, you could provide a paging behavior in compact size classes and a view aligned behavior otherwise.

```swift
@Environment(\.horizontalSizeClass) var sizeClass

var body: some View {
    ScrollView { ... }
        .scrollTargetBehavior(scrollTargetBehavior)
}

 var scrollTargetBehavior: some ScrollTargetBehavior {
    sizeClass == .compact
        ? AnyScrollTargetBehavior(.paging)
        : AnyScrollTargetBehavior(.viewAligned)
}
```

## Topics

### Initializers

- [`init(_:)`](anyscrolltargetbehavior/init(__)~00a2b9.md) — Creates a new type-erase scroll target behavior.

### Instance Properties

- [`base`](anyscrolltargetbehavior/base.md) — The type-erased scroll target behavior.

## Relationships

### Conforms To

- [`ScrollTargetBehavior`](scrolltargetbehavior.md) — A type that defines the scroll behavior of a scrollable view.

## See Also

### Defining scroll targets

- [`scrollTargetBehavior(_:)`](view/scrolltargetbehavior(__)~b68cd3.md) — Sets the scroll behavior of views scrollable in the provided axes.
- [`scrollTargetLayout(isEnabled:)`](view/scrolltargetlayout(isenabled_)~afd319.md) — Configures the outermost layout as a scroll target layout.
- [`ScrollTarget`](scrolltarget.md) — A type defining the target in which a scroll view should try and scroll to.
- [`ScrollTargetBehavior`](scrolltargetbehavior.md) — A type that defines the scroll behavior of a scrollable view.
- [`ScrollTargetBehaviorContext`](scrolltargetbehaviorcontext.md) — The context in which a scroll target behavior updates its scroll target.
- [`PagingScrollTargetBehavior`](pagingscrolltargetbehavior.md) — The scroll behavior that aligns scroll targets to container-based geometry.
- [`ViewAlignedScrollTargetBehavior`](viewalignedscrolltargetbehavior.md) — The scroll behavior that aligns scroll targets to view-based geometry.
- [`ScrollTargetBehaviorProperties`](scrolltargetbehaviorproperties.md) — Properties influencing the scroll view a scroll target behavior applies to.
- [`ScrollTargetBehaviorPropertiesContext`](scrolltargetbehaviorpropertiescontext.md) — The context in which a scroll target behavior can decide its properties.
