export default function MyFiles() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">My Files</h1>
          <p className="text-gray-600 mt-1">Browse files across all connected cloud accounts.</p>
        </div>
        <button className="px-4 py-2 bg-blue-600 text-white rounded-md font-medium hover:bg-blue-700 transition-colors">Upload</button>
      </div>

      <div className="bg-white rounded-xl border border-gray-200 shadow-sm overflow-hidden">
        <table className="w-full text-left">
          <thead className="bg-gray-50 border-b border-gray-200">
            <tr>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Name</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Provider</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Size</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Modified</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-200">
            <tr className="hover:bg-gray-50">
              <td className="px-6 py-4 whitespace-nowrap">No files connected</td>
              <td className="px-6 py-4 text-gray-500 text-sm">—</td>
              <td className="px-6 py-4 text-gray-500 text-sm">—</td>
              <td className="px-6 py-4 text-gray-500 text-sm">—</td>
              <td className="px-6 py-4 text-gray-500 text-sm">—</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  );
}
