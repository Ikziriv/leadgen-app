const std = @import("std");

pub const ProxyManager = struct {
    proxies: [][]const u8,
    index: std.atomic.Value(usize),
    allocator: std.mem.Allocator,

    /// Initialize a new ProxyManager with a list of proxies.
    /// The proxy list is not duplicated, so the slice must remain valid.
    pub fn init(allocator: std.mem.Allocator, proxy_list: [][]const u8) ProxyManager {
        return .{
            .proxies = proxy_list,
            .index = std.atomic.Value(usize).init(0),
            .allocator = allocator,
        };
    }

    /// Get the next proxy in the list using Round Robin rotation.
    /// Returns null if the proxy list is empty.
    pub fn getNextProxy(self: *ProxyManager) ?[]const u8 {
        if (self.proxies.len == 0) return null;
        // Atomic increment for thread-safe rotation
        const idx = self.index.fetchAdd(1, .seq_cst);
        return self.proxies[idx % self.proxies.len];
    }
};
