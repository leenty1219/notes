---
title: "version()"
path: /documentation/coremotion/cmmovementdisordermanager/version()
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/version()
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# version()

*Type Method*

Returns a string that describes the movement disorder algorithm’s current version.

**Availability:** watchOS 5.0+

```swift
class func version() -> String?
```

## Mentioned in

- [Movement disorder algorithm changelog](../movement-disorder-algorithm-changelog.md)

## Discussion

Use this method to determine the algorithm used by the movement disorder manager. If the current device supports gathering movement disorder data, this method returns a string with the version number in `<major>.<minor>.<fix>` format. It returns `nil` anytime [`isAvailable()`](isavailable().md) returns [`false`](../../swift/false.md). For information about the current version, see [Movement disorder algorithm changelog](../movement-disorder-algorithm-changelog.md).

> **Important**
>
>  Your app uses the version of the algorithm provided by the current operating system running on the device. This means the algorithm your app uses might change, without requiring you to rebuild and resubmit your app.

To set up tests that notify you when the version changes, create a unit test that checks the current version against the expected value. You can then use continuous integration to automatically monitor this value with each new release.

```swift
func testForVersionChange() throws {
    let expectedVersion = "1.0.0"
    let currentVersion = CMMovementDisorderManager.version()
    XCTAssertEqual(expectedVersion, currentVersion, "*** The version has changes to \(String(describing: currentVersion)). ***")
}
```

## See Also

### Checking Availablility

- [`isAvailable()`](isavailable().md) — A Boolean value indicating whether the current device supports the movement disorder manager.
- [`authorizationStatus()`](authorizationstatus().md) — A value indicating whether the user has authorized the app to monitor and query for movement disorder data.
