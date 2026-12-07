---
title: "CGPDFDictionaryGetName(_:_:_:)"
path: /documentation/coregraphics/cgpdfdictionarygetname(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdictionarygetname(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFDictionaryGetName(_:_:_:)

*Function*

Returns whether an object with a specified key in a PDF dictionary is a PDF name reference (represented as a constant C string) and, if so, retrieves that name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFDictionaryGetName(_ dict: CGPDFDictionaryRef, _ key: UnsafePointer<CChar>, _ value: UnsafeMutablePointer<UnsafePointer<CChar>?>?) -> Bool
```

## Parameters

- `dict`: A PDF dictionary. If this parameter is not a valid PDF dictionary, the behavior is undefined.
- `key`: The key for the value to retrieve.
- `value`: On input, a pointer to a PDF name reference, represented as a constant C string. If the value associated with the specified key is a reference to a PDF name, then on return, the variable points to the name; otherwise, the value is undefined.

## Return Value

Returns [`true`](../swift/true.md) if there is a character array associated with the specified key; otherwise, [`false`](../swift/false.md).

## See Also

### Getting Data from a Dictionary

- [`CGPDFDictionaryGetArray(_:_:_:)`](cgpdfdictionarygetarray(______)~a3c763.md) — Returns whether there is a PDF array associated with a specified key in a PDF dictionary and, if so, retrieves that array.
- [`CGPDFDictionaryGetBoolean(_:_:_:)`](cgpdfdictionarygetboolean(______)~cf90fc.md) — Returns whether there is a PDF Boolean value associated with a specified key in a PDF dictionary and, if so, retrieves the Boolean value.
- [`CGPDFDictionaryGetCount(_:)`](cgpdfdictionarygetcount(__)~6b4a16.md) — Returns the number of entries in a PDF dictionary.
- [`CGPDFDictionaryGetDictionary(_:_:_:)`](cgpdfdictionarygetdictionary(______)~80209d.md) — Returns whether there is another PDF dictionary associated with a specified key in a PDF dictionary and, if so, retrieves that dictionary.
- [`CGPDFDictionaryGetInteger(_:_:_:)`](cgpdfdictionarygetinteger(______)~0ed479.md) — Returns whether there is a PDF integer associated with a specified key in a PDF dictionary and, if so, retrieves that integer.
- [`CGPDFDictionaryGetNumber(_:_:_:)`](cgpdfdictionarygetnumber(______)~3ba469.md) — Returns whether there is a PDF number associated with a specified key in a PDF dictionary and, if so, retrieves that number.
- [`CGPDFDictionaryGetObject(_:_:_:)`](cgpdfdictionarygetobject(______)~95d501.md) — Returns whether there is a PDF object associated with a specified key in a PDF dictionary and, if so, retrieves that object.
- [`CGPDFDictionaryGetStream(_:_:_:)`](cgpdfdictionarygetstream(______)~cef40f.md) — Returns whether there is a PDF stream associated with a specified key in a PDF dictionary and, if so, retrieves that stream.
- [`CGPDFDictionaryGetString(_:_:_:)`](cgpdfdictionarygetstring(______)~0ea1aa.md) — Returns whether there is a PDF string associated with a specified key in a PDF dictionary and, if so, retrieves that string.
