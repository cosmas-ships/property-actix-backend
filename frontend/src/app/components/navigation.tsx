// app/components/Navigation.tsx
'use client';

export default function Navigation() {
  return (
    <nav className="bg-white dark:bg-gray-800 shadow-sm border-b border-gray-200 dark:border-gray-700">
      <div className="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">
        <div className="flex justify-between h-16">
          <div className="flex items-center">
            <a href="/" className="text-xl font-bold font-mono">
              Property Manager
            </a>
          </div>
          <div className="flex items-center space-x-4">
            <a
              href="/properties"
              className="text-gray-700 dark:text-gray-300 hover:text-gray-900 dark:hover:text-white px-3 py-2 rounded-md text-sm font-medium font-sans transition-colors"
            >
              View Properties
            </a>
            <a
              href="/upload"
              className="bg-blue-600 text-white hover:bg-blue-700 px-3 py-2 rounded-md text-sm font-medium font-sans transition-colors"
            >
              Add Property
            </a>
          </div>
        </div>
      </div>
    </nav>
  );
}