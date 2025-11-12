'use client';

import { useState } from 'react';

interface PropertyForm {
  name: string;
  town: string;
  total_rooms: number;
  active_month: string;
}

interface PropertyResponse {
  id: string;
  name: string;
  town: string;
  total_rooms: number;
  active_month: string;
  created_at: string;
  updated_at: string;
}

export default function PropertyUploadForm() {
  const [formData, setFormData] = useState<PropertyForm>({
    name: '',
    town: '',
    total_rooms: 0,
    active_month: ''
  });
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [message, setMessage] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: name === 'total_rooms' ? parseInt(value) || 0 : value
    }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsSubmitting(true);
    setMessage(null);

    try {
      const response = await fetch('/api/property', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(formData),
      });

      const result = await response.json();

      if (response.ok) {
        const property = result as PropertyResponse;
        setMessage({ 
          type: 'success', 
          text: `Property "${property.name}" created successfully with ID: ${property.id}` 
        });
        // Reset form
        setFormData({
          name: '',
          town: '',
          total_rooms: 0,
          active_month: ''
        });
      } else {
        setMessage({ 
          type: 'error', 
          text: result.error || 'Failed to upload property' 
        });
      }
    } catch (error) {
      setMessage({ 
        type: 'error', 
        text: 'Network error. Please try again.' 
      });
    } finally {
      setIsSubmitting(false);
    }
  };

  // Helper to set today's date as default for active_month
  const setDefaultDate = () => {
    const today = new Date();
    const year = today.getFullYear();
    const month = String(today.getMonth() + 1).padStart(2, '0');
    const day = String(today.getDate()).padStart(2, '0');
    setFormData(prev => ({
      ...prev,
      active_month: `${year}-${month}-${day}`
    }));
  };

  return (
    <div className="max-w-md mx-auto mt-8 p-6 rounded-lg shadow-md bg-(--background) text-(--foreground) border border-gray-200 dark:border-gray-800">
      <h1 className="text-2xl font-bold mb-6 font-mono">Upload Property</h1>
      
      {message && (
        <div 
          className={`p-3 mb-4 rounded-md ${
            message.type === 'success' 
              ? 'bg-green-100 text-green-800 border border-green-200 dark:bg-green-900 dark:text-green-200 dark:border-green-800' 
              : 'bg-red-100 text-red-800 border border-red-200 dark:bg-red-900 dark:text-red-200 dark:border-red-800'
          }`}
        >
          {message.text}
        </div>
      )}

      <form onSubmit={handleSubmit} className="space-y-4">
        <div>
          <label htmlFor="name" className="block text-sm font-medium font-sans mb-2">
            Property Name *
          </label>
          <input
            type="text"
            id="name"
            name="name"
            value={formData.name}
            onChange={handleChange}
            required
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm bg-(--background) text-(--foreground) font-sans focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            placeholder="Enter property name"
            disabled={isSubmitting}
          />
        </div>

        <div>
          <label htmlFor="town" className="block text-sm font-medium font-sans mb-2">
            Town *
          </label>
          <input
            type="text"
            id="town"
            name="town"
            value={formData.town}
            onChange={handleChange}
            required
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm bg-(--background) text-(--foreground) font-sans focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            placeholder="Enter town name"
            disabled={isSubmitting}
          />
        </div>

        <div>
          <label htmlFor="total_rooms" className="block text-sm font-medium font-sans mb-2">
            Total Rooms *
          </label>
          <input
            type="number"
            id="total_rooms"
            name="total_rooms"
            value={formData.total_rooms}
            onChange={handleChange}
            min="0"
            required
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm bg-(--background) text-(--foreground) font-sans focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            placeholder="0"
            disabled={isSubmitting}
          />
        </div>

        <div>
          <div className="flex justify-between items-center mb-2">
            <label htmlFor="active_month" className="block text-sm font-medium font-sans">
              Active Month *
            </label>
            <button
              type="button"
              onClick={setDefaultDate}
              className="text-xs text-blue-600 hover:text-blue-800 dark:text-blue-400 dark:hover:text-blue-300"
              disabled={isSubmitting}
            >
              Set to today
            </button>
          </div>
          <input
            type="date"
            id="active_month"
            name="active_month"
            value={formData.active_month}
            onChange={handleChange}
            required
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm bg-(--background) text-(--foreground) font-sans focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            disabled={isSubmitting}
          />
        </div>

        <button
          type="submit"
          disabled={isSubmitting}
          className="w-full py-2 px-4 border border-transparent rounded-md shadow-sm text-sm font-medium font-sans text-white bg-blue-600 hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 transition-colors duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
        >
          {isSubmitting ? 'Uploading...' : 'Upload Property'}
        </button>
      </form>
    </div>
  );
}