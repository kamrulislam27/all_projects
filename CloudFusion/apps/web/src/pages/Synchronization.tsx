export default function Synchronization() {
  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Synchronization</h1>
        <p className="text-gray-600 mt-1">Set up non-destructive copy synchronization between accounts.</p>
      </div>

      <div className="bg-white p-6 rounded-xl border border-gray-200 shadow-sm">
        <h3 className="text-lg font-semibold text-gray-900 mb-4">Create Sync Job</h3>
        <div className="space-y-4">
          <label className="block text-sm font-medium text-gray-700">Source Account</label>
          <select className="w-full px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 focus:outline-none">
            <option>No accounts connected</option>
          </select>

          <label className="block text-sm font-medium text-gray-700">Destination Account</label>
          <select className="w-full px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 focus:outline-none">
            <option>No accounts connected</option>
          </select>

          <button className="px-4 py-2 bg-blue-600 text-white rounded-md font-medium hover:bg-blue-700 transition-colors">Create Sync Job</button>
        </div>
        <p className="mt-3 text-xs text-gray-500">Default mode: non-destructive copy. Destination files are never automatically deleted.</p>
      </div>
    </div>
  );
}
