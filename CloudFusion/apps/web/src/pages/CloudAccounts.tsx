export default function CloudAccounts() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Cloud Accounts</h1>
          <p className="text-gray-600 mt-1">Connect and manage your cloud storage accounts.</p>
        </div>
        <button className="px-4 py-2 bg-blue-600 text-white rounded-md font-medium hover:bg-blue-700 transition-colors">Connect Account</button>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Google Drive</h3>
          <p className="text-sm text-gray-500 mb-4">Connect your personal Google Drive account.</p>
          <button className="w-full px-4 py-2 border border-gray-300 rounded-md text-sm font-medium hover:bg-gray-50 transition-colors">Connect</button>
        </div>
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Microsoft OneDrive</h3>
          <p className="text-sm text-gray-500 mb-4">Connect your OneDrive account.</p>
          <button className="w-full px-4 py-2 border border-gray-300 rounded-md text-sm font-medium hover:bg-gray-50 transition-colors">Connect</button>
        </div>
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Dropbox</h3>
          <p className="text-sm text-gray-500 mb-4">Connect your Dropbox account.</p>
          <button className="w-full px-4 py-2 border border-gray-300 rounded-md text-sm font-medium hover:bg-gray-50 transition-colors">Connect</button>
        </div>
        <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">WebDAV</h3>
          <p className="text-sm text-gray-500 mb-4">Connect to your WebDAV server.</p>
          <button className="w-full px-4 py-2 border border-gray-300 rounded-md text-sm font-medium hover:bg-gray-50 transition-colors">Connect</button>
        </div>
      </div>
    </div>
  );
}
