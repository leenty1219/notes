---
title: "CVOpenGLESTextureGetTypeID()"
path: /documentation/corevideo/cvopenglestexturegettypeid()
url: https://developer.apple.com/documentation/corevideo/cvopenglestexturegettypeid()
kind: func
module: Core Video
platforms: "iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CVOpenGLESTextureGetTypeID()

*Function*

Returns the Core Foundation type identifier for a Core Video texture-based image buffer.

**Availability:** iOS 5.0+ (deprecated 12.0), iPadOS 5.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
func CVOpenGLESTextureGetTypeID() -> CFTypeID
```

## Return Value

The Core Foundation type identifier for the `CVOpenGLESTextureRef` type.

## See Also

### Inspecting Textures

- [`CVOpenGLESTextureGetTarget(_:)`](cvopenglestexturegettarget(__)~7b192f.md) — Returns the texture target for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetName(_:)`](cvopenglestexturegetname(__)~14a80e.md) — Returns the texture target name for a `CVOpenGLESTextureRef`. *(deprecated)*
- [`CVOpenGLESTextureGetCleanTexCoords(_:_:_:_:_:)`](cvopenglestexturegetcleantexcoords(__________)~0fd9aa.md) — Returns convenient normalized texture coordinates for the part of the image that should be displayed. *(deprecated)*
- [`CVOpenGLESTextureIsFlipped(_:)`](cvopenglestextureisflipped(__)~20dff4.md) — Returns whether the image is flipped vertically or not. *(deprecated)*
