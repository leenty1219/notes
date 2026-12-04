---
title: "init(cgContext:options:)"
path: /documentation/coreimage/cicontext/init(cgcontext:options:)-6p78w
url: https://developer.apple.com/documentation/coreimage/cicontext/init(cgcontext:options:)-6p78w
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(cgContext:options:)

*Initializer*

Creates a Core Image context from a Quartz context, using the specified options.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init(cgContext cgctx: CGContext, options: [CIContextOption : Any]? = nil)
```

## Parameters

- `cgctx`: A Quartz graphics context.
- `options`: A dictionary that contains color space information. You can pass any of the keys defined in [`CIContextOption`](../cicontextoption.md) along with the appropriate value.

## Discussion

After calling this method, Core Image draws content to the specified Quartz graphics context.

When you create a [`CIContext`](../cicontext.md) object using a Quartz graphics context, any transformations that are already set on the Quartz graphics context affect drawing to that context.

> **Note**
>
>  To obtain a Core Image context for the current AppKit drawing context in macOS, use the [`NSGraphicsContext`](../../appkit/nsgraphicscontext.md) [`ciContext`](../../appkit/nsgraphicscontext/cicontext.md) property.
