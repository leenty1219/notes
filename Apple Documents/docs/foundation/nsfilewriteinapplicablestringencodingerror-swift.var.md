---
title: "NSFileWriteInapplicableStringEncodingError"
path: /documentation/foundation/nsfilewriteinapplicablestringencodingerror-swift.var
url: https://developer.apple.com/documentation/foundation/nsfilewriteinapplicablestringencodingerror-swift.var
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileWriteInapplicableStringEncodingError

*Global Variable*

Could not write because the string encoding was not applicable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSFileWriteInapplicableStringEncodingError: Int { get }
```

## Discussion

Access the bad encoding from the `userInfo` dictionary using the [`NSStringEncodingErrorKey`](nsstringencodingerrorkey.md) key.

## See Also

### Error Codes

- [`NSFileNoSuchFileError`](nsfilenosuchfileerror-swift.var.md) — A filesystem operation was attempted on a non-existent file.
- [`NSFileLockingError`](nsfilelockingerror-swift.var.md) — The file could not be locked.
- [`NSFileReadUnknownError`](nsfilereadunknownerror-swift.var.md) — Could not read, for unknown reasons.
- [`NSFileReadNoPermissionError`](nsfilereadnopermissionerror-swift.var.md) — Could not read because of a permission problem.
- [`NSFileReadInvalidFileNameError`](nsfilereadinvalidfilenameerror-swift.var.md) — Could not read because of an invalid file name.
- [`NSFileReadCorruptFileError`](nsfilereadcorruptfileerror-swift.var.md) — Could not read because of a corrupted file, bad format, or similar reason.
- [`NSFileReadNoSuchFileError`](nsfilereadnosuchfileerror-swift.var.md) — Could not read because no such file was found.
- [`NSFileReadInapplicableStringEncodingError`](nsfilereadinapplicablestringencodingerror-swift.var.md) — Could not read because the string encoding wasn’t applicable.
- [`NSFileReadUnsupportedSchemeError`](nsfilereadunsupportedschemeerror-swift.var.md) — Could not read because the specified URL scheme is unsupported.
- [`NSFileReadTooLargeError`](nsfilereadtoolargeerror-swift.var.md) — Could not read because the specified file was too large.
- [`NSFileReadUnknownStringEncodingError`](nsfilereadunknownstringencodingerror-swift.var.md) — Could not read because the string coding of the file couldn’t be determined.
- [`NSFileWriteUnknownError`](nsfilewriteunknownerror-swift.var.md) — Could not write, for unknown reasons.
- [`NSFileWriteNoPermissionError`](nsfilewritenopermissionerror-swift.var.md) — Could not write because of a permission problem.
- [`NSFileWriteInvalidFileNameError`](nsfilewriteinvalidfilenameerror-swift.var.md) — Could not write because of an invalid file name.
- [`NSFileWriteFileExistsError`](nsfilewritefileexistserror-swift.var.md) — Could not perform an operation because the destination file already exists.
