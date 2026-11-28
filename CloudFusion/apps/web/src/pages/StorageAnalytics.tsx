export default function StorageAnalytics() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Storage Analytics</h1>
        <p className="text-gray-600 mt-1">View storage usage across all connected accounts.</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Total Storage</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0 B</p>
          <p className="text-xs text-gray-500 mt-1">No accounts connected</p>
        </div>
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Used Storage</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0 B</p>
          <p className="text-xs text-gray-500 mt-1">No data</p>
        </div>
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">File Count</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0</p>
          <p className="text-xs text-gray-500 mt-1">No data</p>
        </div>
      </div>
    </div>
  );
}
