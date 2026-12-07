---
title: "backgroundMaterial"
path: /documentation/swiftui/environmentvalues/backgroundmaterial
url: https://developer.apple.com/documentation/swiftui/environmentvalues/backgroundmaterial
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# backgroundMaterial

*Instance Property*

The material underneath the current view.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var backgroundMaterial: Material? { get set }
```

## Discussion

This value is `nil` if the current background isn’t one of the standard materials. If you set a material, the standard content styles enable their vibrant rendering modes.

You set this value by calling one of the background modifiers that takes a [`ShapeStyle`](../shapestyle.md), like [`background(_:ignoresSafeAreaEdges:)`](../view/background(__ignoressafeareaedges_)~75ba8d.md) or [`background(_:in:fillStyle:)`](../view/background(__in_fillstyle_)~f1017b.md), and passing in a [`Material`](../material.md). You can also set the value manually, using `nil` to disable vibrant rendering, or a [`Material`](../material.md) instance to enable the vibrancy style associated with the specified material.

## See Also

### Layering views

- [Adding a background to your view](../adding-a-background-to-your-view.md) — Compose a background behind your view and extend it beyond the safe area insets.
- [`ZStack`](../zstack.md) — A view that overlays its subviews, aligning them in both axes.
- [`zIndex(_:)`](../view/zindex(__)~c7ae4d.md) — Controls the display order of overlapping views.
- [`background(alignment:content:)`](../view/background(alignment_content_)~1b8a71.md) — Layers the views that you specify behind this view.
- [`background(_:ignoresSafeAreaEdges:)`](../view/background(__ignoressafeareaedges_)~75ba8d.md) — Sets the view’s background to a style.
- [`background(ignoresSafeAreaEdges:)`](../view/background(ignoressafeareaedges_)~9915a6.md) — Sets the view’s background to the default background style.
- [`background(_:in:fillStyle:)`](../view/background(__in_fillstyle_)~f1017b.md) — Sets the view’s background to an insettable shape filled with a style.
- [`background(in:fillStyle:)`](../view/background(in_fillstyle_)~befe07.md) — Sets the view’s background to an insettable shape filled with the default background style.
- [`overlay(alignment:content:)`](../view/overlay(alignment_content_)~83e003.md) — Layers the views that you specify in front of this view.
- [`overlay(_:ignoresSafeAreaEdges:)`](../view/overlay(__ignoressafeareaedges_)~2774bb.md) — Layers the specified style in front of this view.
- [`overlay(_:in:fillStyle:)`](../view/overlay(__in_fillstyle_)~44d427.md) — Layers a shape that you specify in front of this view.
- [`containerBackground(_:for:)`](../view/containerbackground(__for_)~b8a35a.md) — Sets the container background of the enclosing container using a view.
- [`containerBackground(for:alignment:content:)`](../view/containerbackground(for_alignment_content_)~5063ab.md) — Sets the container background of the enclosing container using a view.
- [`ContainerBackgroundPlacement`](../containerbackgroundplacement.md) — The placement of a container background.
