---
title: "Animatable"
path: /documentation/swiftui/animatable
url: https://developer.apple.com/documentation/swiftui/animatable
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Animatable

*Protocol*

A type that describes how to animate a property of a view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol Animatable
```

## Overview

When an animatable value changes inside a [`withAnimation(_:_:)`](withanimation(____)~b00782.md) block (or is affected by an `animation(_:value:)` modifier), SwiftUI reads the old and new [`animatableData`](animatable/animatabledata-6nydg.md) values, then interpolates between them over successive frames using [`VectorArithmetic`](vectorarithmetic.md) operations. The framework calls the [`animatableData`](animatable/animatabledata-6nydg.md) setter on each frame, giving your type a chance to update any derived state.

### Use the Animatable macro

To conform a type to the `Animatable` protocol, use the [`Animatable()`](animatable().md) macro to avoid writing the [`animatableData`](animatable/animatabledata-6nydg.md) property by hand:

```swift
@Animatable
struct RingSegment: Shape {
    var startAngle: Angle
    var endAngle: Angle
    // ...
}
```

The macro inspects every stored property. Properties whose types conform to `VectorArithmetic` or `Animatable` are included in the synthesized [`animatableData`](animatable/animatabledata-6nydg.md). If a property cannot participate, the macro emits an error suggesting you mark it with [`AnimatableIgnored()`](animatableignored().md) or conform its type to `VectorArithmetic` or `Animatable`:

```swift
@Animatable
struct RingSegment: Shape {
    var startAngle: Angle
    var endAngle: Angle
    @AnimatableIgnored var isOpaque: Bool
    // ...
}
```

### Manual conformance for custom interpolation

Reach for a handwritten [`animatableData`](animatable/animatabledata-6nydg.md) when the interpolated value needs custom logic that does not correspond one-to-one with a stored property, such as normalization, clamping, or driving a derived value.

Use [`AnimatableValues`](animatablevalues.md) (26.0+ releases) to group multiple animated properties, or [`AnimatablePair`](animatablepair.md) on earlier deployment targets:

```swift
struct WaveShape: Shape {
    var amplitude: CGFloat
    var phase: CGFloat
    var maxAmplitude: CGFloat

    var animatableData:
        AnimatableValues<CGFloat, CGFloat>
    {
        get {
            AnimatableValues(amplitude, phase)
        }
        set {
            amplitude = min(
                max(newValue.value.0, 0),
                maxAmplitude)
            phase = newValue.value.1
                .truncatingRemainder(
                    dividingBy: 2 * .pi)
        }
    }

    // ...
}
```

## Topics

### Animating data

- [`Animatable()`](animatable().md) — A member and extension macro that, when applied to a struct, class or enum declaration, synthesizes the conformance to `Animatable` and its requirement, the `animatableData` property using the existing animatable properties of the type t...
- [`AnimatableIgnored()`](animatableignored().md) — An accessor macro that marks a property of a type to be excluded from the `animatableData` synthesis:
- [`animatableData`](animatable/animatabledata-6nydg.md) — The data to animate.
- [`AnimatableData`](animatable/animatabledata-swift.associatedtype.md) — The type defining the data to animate.

## Relationships

### Inherited By

- [`AnimatableModifier`](animatablemodifier.md) — A modifier that can create another modifier with animation. *(deprecated)*
- [`GeometryEffect`](geometryeffect.md) — An effect that changes the visual appearance of a view, largely without changing its ancestors or descendants.
- [`InsettableShape`](insettableshape.md) — A shape type that is able to inset itself to produce another shape.
- [`Layout`](layout.md) — A type that defines the geometry of a collection of views.
- [`RoundedRectangularShape`](roundedrectangularshape.md) — A protocol of [`InsettableShape`](insettableshape.md) that describes a rounded rectangular shape.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`TextRenderer`](textrenderer.md) — A value that can replace the default text view rendering behavior.
- [`VisualEffect`](visualeffect.md) — Visual Effects change the visual appearance of a view without changing its ancestors or descendents.

### Conforming Types

- [`Angle`](angle.md) — A geometric angle whose value you access in either radians or degrees.
- [`AnyLayout`](anylayout.md) — A type-erased instance of the layout protocol.
- [`AnyShape`](anyshape.md) — A type-erased shape value.
- [`ButtonBorderShape`](buttonbordershape.md) — A shape used to draw a button’s border.
- [`Capsule`](capsule.md) — A capsule shape aligned inside the frame of the view containing it.
- [`Circle`](circle.md) — A circle centered on the frame of the view containing it.
- [`Color.Resolved`](color/resolved.md) — A concrete color value.
- [`Color.ResolvedHDR`](color/resolvedhdr.md) — A concrete color value, including HDR headroom information.
- [`ConcentricRectangle`](concentricrectangle.md) — A shape whose corners you configure, individually or uniformly, to be squared, rounded, or concentric relative to a container shape’s corners.
- [`ContainerRelativeShape`](containerrelativeshape.md) — A shape whose dimensions the system calculates from an inset version of the current container shape.
- [`DefaultGlassEffectShape`](defaultglasseffectshape.md) — The default shape applied by glass effects, a capsule.
- [`Edge.Corner.Style`](edge/corner/style.md) — A style that describes the corner of a rectangular shape.
- [`EdgeInsets`](edgeinsets.md) — The inset distances for the sides of a rectangle.
- [`EdgeInsets3D`](edgeinsets3d.md) — The inset distances for the faces of a 3D volume.
- [`Ellipse`](ellipse.md) — An ellipse aligned inside the frame of the view containing it.
- [`EmptyVisualEffect`](emptyvisualeffect.md) — The base visual effect that you apply additional effect to.
- [`GridLayout`](gridlayout.md) — A grid that you can use in conditional layouts.
- [`HStackLayout`](hstacklayout.md) — A horizontal container that you can use in conditional layouts.
- [`LayoutRotationUnaryLayout`](layoutrotationunarylayout.md) — A layout that rotates the space containing a view.
- [`ModifiedContent`](modifiedcontent.md) — A value with a modifier applied to it.
- [`OffsetShape`](offsetshape.md) — A shape with a translation offset transform applied to it.
- [`Path`](path.md) — The outline of a 2D shape.
- [`Rectangle`](rectangle.md) — A rectangular shape aligned inside the frame of the view containing it.
- [`RectangleCornerRadii`](rectanglecornerradii.md) — Describes the corner radius values of a rounded rectangle with uneven corners.
- [`RotatedShape`](rotatedshape.md) — A shape with a rotation transform applied to it.
- [`RoundedRectangle`](roundedrectangle.md) — A rectangular shape with rounded corners, aligned inside the frame of the view containing it.
- [`RoundedRectangularShapeCorners`](roundedrectangularshapecorners.md) — A type describing the corner styles of a [`RoundedRectangularShape`](roundedrectangularshape.md).
- [`ScaledShape`](scaledshape.md) — A shape with a scale transform applied to it.
- [`SpatialContainer`](spatialcontainer.md) — A layout container that aligns overlapping content in 3D space.
- [`StrokeStyle`](strokestyle.md) — The characteristics of a stroke that traces a path.
- [`TextInputBorderShape`](textinputbordershape.md) — A shape used to draw the border of a text input control.
- [`TransformedShape`](transformedshape.md) — A shape with an affine transform applied to it.
- [`UnevenRoundedRectangle`](unevenroundedrectangle.md) — A rectangular shape with rounded corners with different values, aligned inside the frame of the view containing it.
- [`UnitPoint`](unitpoint.md) — A normalized 2D point in a view’s coordinate space.
- [`UnitPoint3D`](unitpoint3d.md) — A normalized 3D point in a view’s coordinate space.
- [`VStackLayout`](vstacklayout.md) — A vertical container that you can use in conditional layouts.
- [`ZStackLayout`](zstacklayout.md) — An overlaying container that you can use in conditional layouts.

## See Also

### Making data animatable

- [`AnimatableValues`](animatablevalues.md)
- [`AnimatablePair`](animatablepair.md) — A pair of animatable values, which is itself animatable.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.
- [`EmptyAnimatableData`](emptyanimatabledata.md) — An empty type for animatable data.
- [`AnimatableModifier`](animatablemodifier.md) — A modifier that can create another modifier with animation. *(deprecated)*
