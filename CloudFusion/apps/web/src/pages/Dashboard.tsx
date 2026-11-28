export default function Dashboard() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Dashboard</h1>
        <p className="text-gray-600 mt-1">Welcome to CloudFusion — manage all your cloud storage from one place.</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Connected Accounts</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0</p>
          <p className="text-xs text-gray-500 mt-1">Google Drive • OneDrive • Dropbox • WebDAV</p>
        </div>

        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Storage Used</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0 B</p>
          <p className="text-xs text-gray-500 mt-1">No accounts connected</p>
        </div>

        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Active Transfers</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">0</p>
          <p className="text-xs text-gray-500 mt-1">No running jobs</p>
        </div>

        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-sm font-medium text-gray-500 uppercase tracking-wider">Desktop Device</h3>
          <p className="text-3xl font-bold mt-2 text-gray-900">Offline</p>
          <p className="text-xs text-gray-500 mt-1">Not registered</p>
        </div>
      </div>

      <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
        <h3 className="text-lg font-semibold text-gray-900 mb-4">Recent Activity</h3>
        <div className="text-center py-8 text-gray-500">
          No recent activity. Connect your first cloud account to get started.
        </div>
      </div>
    </div>
  );
}
