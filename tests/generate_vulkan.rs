//! Integration tests for Vulkan loader generation.
//!
//! These tests require that the bundled XML files are populated.
//! They also attempt a C compile step if `cc` is available on PATH.
//!
//! Vulkan WSI headers (X11/Xlib.h, windows.h, etc.) are behind `#ifdef`
//! guards that are not defined during the compile check, so they pose no
//! issue even without a Vulkan SDK installed.

mod common;
use common::{assert_c_output_exists, generate, read_header, read_source, try_compile_c};

// ---------------------------------------------------------------------------
// Core Vulkan generation
// ---------------------------------------------------------------------------

#[test]
fn vulkan_13_generates_expected_files() {
    let dir = generate(&["--api", "vk=1.3"], &[]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

#[test]
fn vulkan_13_with_loader_generates_and_compiles() {
    let dir = generate(&["--api", "vk=1.3"], &["--loader"]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

#[test]
fn vulkan_13_with_alias_generates_and_compiles() {
    let dir = generate(&["--api", "vk=1.3"], &["--alias"]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

#[test]
fn vulkan_13_all_flags_generates_and_compiles() {
    let dir = generate(&["--api", "vk=1.3"], &["--alias", "--loader"]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

#[test]
fn vulkan_latest_version_generates() {
    // No version — should use latest available.
    let dir = generate(&["--api", "vulkan"], &[]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

#[test]
fn vulkan_long_name_matches_short_name_output() {
    // "--api vulkan=1.3" must behave exactly like "--api vk=1.3": the output
    // stem is the CLI-canonical short name (vk.h / vk.c), never vulkan.*.
    let dir = generate(&["--api", "vulkan=1.3"], &[]);
    assert_c_output_exists(dir.path(), "vk");
    try_compile_c(dir.path());
}

// ---------------------------------------------------------------------------
// Content smoke tests
// ---------------------------------------------------------------------------

#[test]
fn vulkan_header_has_core_commands() {
    let dir = generate(&["--api", "vk=1.3", "--extensions", ""], &[]);
    let header = read_header(dir.path(), "vk");

    // Fundamental Vulkan entry points that must always be present.
    assert!(
        header.contains("PFN_vkCreateInstance"),
        "missing PFN_vkCreateInstance"
    );
    assert!(
        header.contains("PFN_vkCreateDevice"),
        "missing PFN_vkCreateDevice"
    );
    assert!(
        header.contains("PFN_vkGetDeviceProcAddr"),
        "missing PFN_vkGetDeviceProcAddr"
    );
    assert!(
        header.contains("PFN_vkGetInstanceProcAddr"),
        "missing PFN_vkGetInstanceProcAddr"
    );
}

#[test]
fn vulkan_header_has_version_macros() {
    let dir = generate(&["--api", "vk=1.3", "--extensions", ""], &[]);
    let header = read_header(dir.path(), "vk");

    assert!(
        header.contains("VK_VERSION_1_0 1"),
        "missing VK_VERSION_1_0"
    );
    assert!(
        header.contains("VK_VERSION_1_1 1"),
        "missing VK_VERSION_1_1"
    );
    assert!(
        header.contains("VK_VERSION_1_2 1"),
        "missing VK_VERSION_1_2"
    );
    assert!(
        header.contains("VK_VERSION_1_3 1"),
        "missing VK_VERSION_1_3"
    );
}

#[test]
fn vulkan_10_does_not_have_13_features() {
    let dir = generate(&["--api", "vk=1.0", "--extensions", ""], &[]);
    let header = read_header(dir.path(), "vk");

    assert!(
        header.contains("VK_VERSION_1_0 1"),
        "missing VK_VERSION_1_0"
    );
    // 1.1+ features should not appear when targeting 1.0.
    assert!(
        !header.contains("VK_VERSION_1_1 1"),
        "VK_VERSION_1_1 should be absent when targeting 1.0"
    );
}

// ---------------------------------------------------------------------------
// Physical device extension pre-loading
// ---------------------------------------------------------------------------

#[test]
fn vulkan_has_physical_device_extension_loader() {
    let dir = generate(
        &[
            "--api",
            "vk=1.3",
            "--extensions",
            "VK_KHR_fragment_shading_rate",
        ],
        &[],
    );
    let header = read_header(dir.path(), "vk");
    let source = read_source(dir.path(), "vk");

    // Header should declare all four variants.
    assert!(
        header.contains("gloamVulkanLoadPhysicalDeviceExtension("),
        "missing singular non-context declaration"
    );
    assert!(
        header.contains("gloamVulkanLoadPhysicalDeviceExtensionContext("),
        "missing singular context declaration"
    );
    assert!(
        header.contains("gloamVulkanLoadPhysicalDeviceExtensions("),
        "missing plural non-context declaration"
    );
    assert!(
        header.contains("gloamVulkanLoadPhysicalDeviceExtensionsContext("),
        "missing plural context declaration"
    );

    // Source should contain the implementation using instance loading.
    assert!(
        source.contains("gloamVulkanLoadPhysicalDeviceExtensionsContext"),
        "missing LoadPhysicalDeviceExtensionsContext implementation"
    );
}

// ---------------------------------------------------------------------------
// Inline dispatch and VK_NO_PROTOTYPES
// ---------------------------------------------------------------------------

#[test]
fn vulkan_header_uses_inline_dispatch() {
    let dir = generate(&["--api", "vk=1.3", "--extensions", ""], &[]);
    let header = read_header(dir.path(), "vk");

    // Inline functions should be present, not macro dispatch.
    assert!(
        header.contains("GLOAM_FORCE_INLINE"),
        "missing GLOAM_FORCE_INLINE inline dispatch functions"
    );
    assert!(
        !header.contains("#define vkCreateInstance (gloam_vk_context."),
        "should not use #define macro dispatch for Vulkan"
    );
}

// ---------------------------------------------------------------------------
// External headers mode
// ---------------------------------------------------------------------------

#[test]
fn vulkan_external_headers_does_not_bundle_vulkan_headers() {
    let dir = generate(
        &["--api", "vk=1.3", "--extensions", ""],
        &["--external-headers"],
    );

    // xxhash.h should still be bundled (used by the generated .c).
    assert!(
        dir.path().join("include").join("xxhash.h").exists(),
        "xxhash.h should still be bundled in external-headers mode"
    );

    // vk_platform.h and vk_video/ should NOT be bundled.
    assert!(
        !dir.path()
            .join("include")
            .join("vulkan")
            .join("vk_platform.h")
            .exists(),
        "vk_platform.h should not be bundled in external-headers mode"
    );
    assert!(
        !dir.path().join("include").join("vk_video").exists(),
        "vk_video/ should not be bundled in external-headers mode"
    );
}

#[test]
fn vulkan_external_headers_generates() {
    let dir = generate(
        &["--api", "vk=1.3", "--extensions", ""],
        &["--external-headers"],
    );
    assert_c_output_exists(dir.path(), "vk");

    let header = read_header(dir.path(), "vk");

    // Should include upstream vulkan headers.
    assert!(
        header.contains("#include <vulkan/vulkan_core.h>"),
        "external-headers mode should include vulkan_core.h"
    );

    // Should NOT embed type definitions.
    assert!(
        !header.contains("typedef enum VkStructureType"),
        "external-headers mode should not embed Vulkan enum types"
    );

    // Should NOT emit PFN typedefs.
    assert!(
        !header.contains("typedef VkResult (VKAPI_PTR *PFN_vkCreateInstance)"),
        "external-headers mode should not embed PFN typedefs"
    );

    // Should NOT have conflict guards (no #error).
    assert!(
        !header.contains("#error"),
        "external-headers mode should not emit #error conflict guards"
    );

    // Context struct should still be present.
    assert!(
        header.contains("GloamVulkanContext"),
        "context struct should be present in external-headers mode"
    );

    // Inline dispatch and VK_NO_PROTOTYPES should still be present.
    assert!(
        header.contains("GLOAM_FORCE_INLINE"),
        "inline dispatch should be present in external-headers mode"
    );
    assert!(
        header.contains("#ifndef VK_NO_PROTOTYPES"),
        "VK_NO_PROTOTYPES guard should be present in external-headers mode"
    );
}

#[test]
fn vulkan_external_headers_with_loader_generates() {
    let dir = generate(&["--api", "vk=1.3"], &["--external-headers", "--loader"]);
    assert_c_output_exists(dir.path(), "vk");
}

#[test]
fn vulkan_external_headers_with_all_extensions_generates() {
    let dir = generate(&["--api", "vk=1.3"], &["--external-headers"]);
    assert_c_output_exists(dir.path(), "vk");

    let header = read_header(dir.path(), "vk");

    // Platform-specific headers should be conditionally included.
    assert!(
        header.contains("#ifdef VK_USE_PLATFORM_WIN32_KHR"),
        "external-headers should have Win32 platform guard"
    );
    assert!(
        header.contains("#include <vulkan/vulkan_win32.h>"),
        "external-headers should include vulkan_win32.h"
    );
}

// ---------------------------------------------------------------------------
// Vulkan with explicit extension selection
// ---------------------------------------------------------------------------

#[test]
fn vulkan_with_extension_filter_generates() {
    let dir = generate(
        &["--api", "vk=1.3", "--extensions", "VK_KHR_swapchain"],
        &[],
    );
    let header = read_header(dir.path(), "vk");
    assert!(
        header.contains("KHR_swapchain"),
        "VK_KHR_swapchain should be present when explicitly requested"
    );
    try_compile_c(dir.path());
}

// ---------------------------------------------------------------------------
// Extension scope partitioning and the probe API
// ---------------------------------------------------------------------------

#[test]
fn vulkan_partitions_extension_tables_by_scope() {
    // VK_KHR_swapchain (device) pulls in VK_KHR_surface (instance), so both
    // scope tables must be emitted, each holding its own extension.
    let dir = generate(
        &["--api", "vk=1.0", "--extensions", "VK_KHR_swapchain"],
        &[],
    );
    let source = read_source(dir.path(), "vk");

    let inst_table = source
        .split("kExtIdxInstance_vk[] = {")
        .nth(1)
        .and_then(|s| s.split("};").next())
        .expect("missing kExtIdxInstance_vk table");
    let dev_table = source
        .split("kExtIdxDevice_vk[] = {")
        .nth(1)
        .and_then(|s| s.split("};").next())
        .expect("missing kExtIdxDevice_vk table");

    assert!(
        inst_table.contains("VK_KHR_surface") && !inst_table.contains("VK_KHR_swapchain"),
        "instance table must hold exactly the instance-scope extensions"
    );
    assert!(
        dev_table.contains("VK_KHR_swapchain") && !dev_table.contains("VK_KHR_surface"),
        "device table must hold exactly the device-scope extensions"
    );

    // Detection is exact assignment per scope — the |= accumulation is gone.
    assert!(
        source.contains("gloam_vk_assign_ext_slots"),
        "missing exact-assignment helper"
    );
    assert!(
        !source.contains("extArray[extIdx] |="),
        "extension flags must never be OR-merged"
    );
}

#[test]
fn vulkan_discover_invalidates_on_physical_device_change() {
    let dir = generate(
        &["--api", "vk=1.0", "--extensions", "VK_KHR_swapchain"],
        &["--loader"],
    );
    let header = read_header(dir.path(), "vk");
    let source = read_source(dir.path(), "vk");

    assert!(
        header.contains("VkPhysicalDevice vk_loaded_physical_device;"),
        "context must cache the physical device its state came from"
    );
    assert!(
        source.contains("context->vk_loaded_physical_device != physical_device"),
        "discover must detect a physical-device change"
    );
    assert!(
        source.contains("context->vk_found_device_exts = 0;"),
        "a physical-device change must invalidate the device extension cache"
    );
}

#[test]
fn vulkan_probe_api_declared_and_implemented() {
    let dir = generate(
        &["--api", "vk=1.0", "--extensions", "VK_KHR_swapchain"],
        &[],
    );
    let header = read_header(dir.path(), "vk");
    let source = read_source(dir.path(), "vk");

    assert!(
        header.contains("typedef struct GloamVulkanExtensions"),
        "missing GloamVulkanExtensions snapshot type"
    );
    for decl in [
        "gloamVulkanQueryInstanceExtensionsContext(",
        "gloamVulkanQueryInstanceExtensions(",
        "gloamVulkanQueryDeviceExtensionsContext(",
        "gloamVulkanQueryDeviceExtensions(",
        "gloamVulkanHashExtensionProperties(",
        "gloamVulkanLoadInstanceFromQueryContext(",
        "gloamVulkanLoadInstanceFromQuery(",
        "gloamVulkanLoadDeviceFromQueryContext(",
        "gloamVulkanLoadDeviceFromQuery(",
    ] {
        assert!(header.contains(decl), "missing declaration: {decl}");
        assert!(source.contains(decl), "missing implementation: {decl}");
    }

    // The snapshot type carries the same named flags as the context.
    let probe = header
        .split("typedef struct GloamVulkanExtensions")
        .nth(1)
        .and_then(|s| s.split("} GloamVulkanExtensions;").next())
        .expect("malformed GloamVulkanExtensions");
    assert!(
        probe.contains("unsigned char KHR_swapchain;"),
        "snapshot must expose named per-extension flags"
    );

    try_compile_c(dir.path());
}

#[test]
fn vulkan_without_extensions_omits_probe_api() {
    // With no extensions there is nothing to probe; the snapshot type would
    // have a zero-length array, so the whole surface is omitted.
    let dir = generate(&["--api", "vk=1.0", "--extensions", ""], &[]);
    let header = read_header(dir.path(), "vk");
    assert!(
        !header.contains("GloamVulkanExtensions"),
        "probe API should be omitted when no extensions are selected"
    );
    try_compile_c(dir.path());
}

#[test]
fn vulkan_warns_on_unusable_requested_extensions() {
    // Selection drops an explicitly requested extension that the spec has
    // disabled or never declared.  That used to happen silently, which is how
    // VK_KHR_portability_subset (retired in Vulkan 1.4.370) quietly vanished
    // from the example loaders.  Each such name must now get a warning.
    let dir = tempfile::TempDir::new().unwrap();
    let output = common::gloam()
        .args([
            "--api",
            "vk=1.3",
            "--extensions",
            "VK_KHR_swapchain,VK_KHR_portability_subset,VK_KHR_not_a_real_extension",
            "--out-path",
            dir.path().to_str().unwrap(),
            "c",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "unusable names warn, not fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("'VK_KHR_portability_subset' is marked supported=\"disabled\""),
        "disabled extension must be diagnosed, got: {stderr}"
    );
    assert!(
        stderr.contains("'VK_KHR_not_a_real_extension' is not declared"),
        "unknown extension must be diagnosed, got: {stderr}"
    );
    assert!(
        !stderr.contains("'VK_KHR_swapchain'"),
        "usable extension must not be diagnosed, got: {stderr}"
    );
}
