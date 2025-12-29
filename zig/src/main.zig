const std = @import("std");
const http = std.http;
const ProxyManager = @import("proxy/manager.zig").ProxyManager;

pub fn main() !void {
    // 1. Setup Fixed Buffer Allocator (Max efficiency: no heap fragmentation for this example)
    var buffer: [4096]u8 = undefined;
    var fba = std.heap.FixedBufferAllocator.init(&buffer);
    const allocator = fba.allocator();

    // 2. Define Proxies
    var proxies = [_][]const u8{
        "http://1.2.3.4:8080",
        "http://5.6.7.8:8080",
        "http://9.10.11.12:8080",
    };

    var manager = ProxyManager.init(allocator, &proxies);

    // 3. Setup HTTP Client
    var client = http.Client{ .allocator = allocator };
    defer client.deinit();

    // 4. Simulate a request with a rotated proxy
    if (manager.getNextProxy()) |current_proxy| {
        std.debug.print("Using Proxy: {s}\n", .{current_proxy});

        // In a real Zig scraper, you would parse 'current_proxy' and assign to client options.
        // e.g. client.proxy = ...
    } else {
        std.debug.print("No proxies available.\n", .{});
    }

    std.debug.print("Scraping engine initialized with zero-heap-churn architecture.\n", .{});
}
