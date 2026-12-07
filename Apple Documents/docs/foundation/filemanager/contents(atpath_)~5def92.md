---
title: "contents(atPath:)"
path: /documentation/foundation/filemanager/contents(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/contents(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contents(atPath:)

*Instance Method*

Returns the contents of the file at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contents(atPath path: String) -> Data?
```

## Parameters

- `path`: The path of the file whose contents you want.

## Return Value

An [`NSData`](../nsdata.md) object with the contents of the file. If `path` specifies a directory, or if some other error occurs, this method returns `nil`.

## See Also

### Related Documentation

- [`createFile(atPath:contents:attributes:)`](createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.

### Getting and comparing file contents

- [`contentsEqual(atPath:andPath:)`](contentsequal(atpath_andpath_)~1a4b13.md) — Returns a Boolean value that indicates whether the files or directories in specified paths have the same contents.
