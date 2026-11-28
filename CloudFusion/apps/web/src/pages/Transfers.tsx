export default function Transfers() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Transfers</h1>
          <p className="text-gray-600 mt-1">Monitor and manage your file transfers.</p>
        </div>
        <button className="px-4 py-2 bg-blue-600 text-white rounded-md font-medium hover:bg-blue-700 transition-colors">New Transfer</button>
      </div>

      <div className="bg-white rounded-xl border border-gray-200 shadow-sm overflow-hidden">
        <table className="w-full text-left">
          <thead className="bg-gray-50 border-b border-gray-200">
            <tr>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Job</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Source</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Destination</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Status</th>
              <th className="px-6 py-3 text-sm font-medium text-gray-600">Execution</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-200">
            <tr className="hover:bg-gray-50">
              <td className="px-6 py-4 whitespace-nowrap">No transfers</td>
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
