---
title: "image(forResource:)"
path: /documentation/foundation/bundle/image(forresource:)
url: https://developer.apple.com/documentation/foundation/bundle/image(forresource:)
kind: method
module: Foundation
platforms: "macOS 10.7+"
---

# image(forResource:)

*Instance Method*

Returns an `NSImage` instance associated with the specified name, which can be backed by multiple files representing different resolution versions of the image.

**Availability:** macOS 10.7+

```swift
func image(forResource name: NSImage.Name) -> NSImage?
```

## Parameters

- `name`: The filename of the image resource file. Including a filename extension is optional.

## Return Value

The `NSImage` object associated with the specified name, or `nil` if no file is found.

## Discussion

This method accommodates Apple’s naming conventions for high-resolution versions of the image. For example, if your bundle contains files named `button.png`, `button@2x.png`, and `button.pdf` then `imageForResource:@"button"` returns an `NSImage` object backed by all three files. Each time the `NSImage` object is drawn, it selects the representation best for the drawing context.

Images requested using this method whose name ends in the word `Template` are automatically marked as template images.

This method does not look up images based on [`setName(_:)`](../../appkit/nsimage/setname(__)~5b2fd6.md) or get named system images. Use [`init(named:)`](../../appkit/nsimage/init(named_)~8e2b57.md) for that purpose.

This method does not cache its search results.

## See Also

### Related Documentation

- [`init(named:)`](../../appkit/nsimage/init(named_)~8e2b57.md) — Returns the image object associated with the specified name.

### Finding image resources

- [`urlForImageResource(_:)`](urlforimageresource(__)~597873.md) — Returns the location of the specified image resource as an NSURL.
- [`pathForImageResource(_:)`](pathforimageresource(__)~e8cec9.md) — Returns the location of the specified image resource file.
