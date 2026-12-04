---
title: "CGPSConverter"
path: /documentation/coregraphics/cgpsconverter
url: https://developer.apple.com/documentation/coregraphics/cgpsconverter
kind: class
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverter

*Class*

An opaque data type used to convert PostScript data to PDF data.

**Availability:** Mac Catalyst, macOS

```swift
class CGPSConverter
```

## Overview

The PostScript data is supplied by a data provider and written into a data consumer. When you create a PostScript converter object, you can supply callback functions to invoke at various stages of the conversion process.

## Topics

### Initializers

- [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md) — Creates a new PostScript converter.

### Instance Properties

- [`isConverting`](cgpsconverter/isconverting.md) — Checks whether the converter is currently converting data.

### Type Properties

- [`typeID`](cgpsconverter/typeid.md) — Returns the Core Foundation type identifier for PostScript converters.

### Instance Methods

- [`abort()`](cgpsconverter/abort().md) — Tells a PostScript converter to abort a conversion at the next available opportunity.
- [`convert(_:consumer:options:)`](cgpsconverter/convert(__consumer_options_)~81a9e9.md) — Uses a PostScript converter to convert PostScript data to PDF data.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
