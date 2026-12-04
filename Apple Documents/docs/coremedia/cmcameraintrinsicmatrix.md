---
title: "CMCameraIntrinsicMatrix"
path: /documentation/coremedia/cmcameraintrinsicmatrix
url: https://developer.apple.com/documentation/coremedia/cmcameraintrinsicmatrix
kind: struct
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMCameraIntrinsicMatrix

*Structure*

A matrix that describes the camera’s intrinsic properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CMCameraIntrinsicMatrix
```

## Overview

This matrix has the following content

```
 fx  0   ox
 0   fy  oy
 0   0   1
```

fx and fy are the focal length in pixels. For square pixels, they will have the same value. ox and oy are the coordinates of the principal point. The origin is the upper left of the frame.

## Topics

### Initializers

- [`init(matrix:)`](cmcameraintrinsicmatrix/init(matrix_)~3e37a4.md)

### Instance Properties

- [`matrix`](cmcameraintrinsicmatrix/matrix.md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
