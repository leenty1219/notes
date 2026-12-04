---
title: "CGPDFArrayGetCount(_:)"
path: /documentation/coregraphics/cgpdfarraygetcount(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfarraygetcount(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFArrayGetCount(_:)

*Function*

Returns the number of items in a PDF array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFArrayGetCount(_ array: CGPDFArrayRef) -> Int
```

## Parameters

- `array`: A PDF array. If this parameter is not a valid PDF array, the behavior is undefined.

## Return Value

Returns the number of items in the array.

## See Also

### Getting Data from a PDF Array

- [`CGPDFArrayGetArray(_:_:_:)`](cgpdfarraygetarray(______)~1b5ada.md) — Returns whether an object at a given index in a PDF array is another PDF array and, if so, retrieves that array.
- [`CGPDFArrayGetBoolean(_:_:_:)`](cgpdfarraygetboolean(______)~b4cb78.md) — Returns whether an object at a given index in a PDF array is a PDF Boolean and, if so, retrieves that Boolean.
- [`CGPDFArrayGetDictionary(_:_:_:)`](cgpdfarraygetdictionary(______)~6736d2.md) — Returns whether an object at a given index in a PDF array is a PDF dictionary and, if so, retrieves that dictionary.
- [`CGPDFArrayGetInteger(_:_:_:)`](cgpdfarraygetinteger(______)~fa85a6.md) — Returns whether an object at a given index in a PDF array is a PDF integer and, if so, retrieves that object.
- [`CGPDFArrayGetName(_:_:_:)`](cgpdfarraygetname(______)~8ce0b7.md) — Returns whether an object at a given index in a PDF array is a PDF name reference (represented as a constant C string) and, if so, retrieves that name.
- [`CGPDFArrayGetNull(_:_:)`](cgpdfarraygetnull(____)~9a7070.md) — Returns whether an object at a given index in a Quartz PDF array is a PDF null.
- [`CGPDFArrayGetNumber(_:_:_:)`](cgpdfarraygetnumber(______)~2be159.md) — Returns whether an object at a given index in a PDF array is a PDF number and, if so, retrieves that object.
- [`CGPDFArrayGetObject(_:_:_:)`](cgpdfarraygetobject(______)~42d612.md) — Returns whether an object at a given index in a PDF array is a PDF object and, if so, retrieves that object.
- [`CGPDFArrayGetStream(_:_:_:)`](cgpdfarraygetstream(______)~241211.md) — Returns whether an object at a given index in a PDF array is a PDF stream and, if so, retrieves that stream.
- [`CGPDFArrayGetString(_:_:_:)`](cgpdfarraygetstring(______)~e91977.md) — Returns whether an object at a given index in a PDF array is a PDF string and, if so, retrieves that string.
