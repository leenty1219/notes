---
title: "path(forSoundResource:)"
path: /documentation/foundation/bundle/path(forsoundresource:)
url: https://developer.apple.com/documentation/foundation/bundle/path(forsoundresource:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# path(forSoundResource:)

*Instance Method*

Returns the location of the specified sound resource file.

**Availability:** macOS 10.0+

```swift
func path(forSoundResource name: NSSound.Name) -> String?
```

## Parameters

- `name`: The name of the sound resource file, without any pathname information. Including a filename extension is optional

## Return Value

The absolute pathname of the resource file or `nil` if the file was not found.

## Discussion

Sound resources are those files in the bundle that are recognized by the `NSSound` class. The types of sound files can be determined by calling the `soundUnfilteredFileTypes` method of `NSSound`.

## See Also

### Related Documentation

- [`path(forResource:ofType:)`](path(forresource_oftype_)~a0c9d9.md) — Returns the full pathname for the resource identified by the specified name and file extension.
