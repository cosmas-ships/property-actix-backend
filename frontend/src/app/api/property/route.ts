import { NextRequest, NextResponse } from 'next/server';

// Your Rust backend base URL
const RUST_BACKEND_URL = 'http://localhost:8080';

export async function POST(request: NextRequest) {
  try {
    const body = await request.json();
    
    // Validate required fields
    const { name, town, total_rooms, active_month } = body;
    
    if (!name || !town || total_rooms === undefined || !active_month) {
      return NextResponse.json(
        { error: 'Missing required fields' },
        { status: 400 }
      );
    }

    // Validate data types
    if (typeof name !== 'string' || typeof town !== 'string') {
      return NextResponse.json(
        { error: 'Invalid data types' },
        { status: 400 }
      );
    }

    if (typeof total_rooms !== 'number' || total_rooms < 0) {
      return NextResponse.json(
        { error: 'Total rooms must be a positive number' },
        { status: 400 }
      );
    }

    // Validate date format (YYYY-MM-DD)
    const dateRegex = /^\d{4}-\d{2}-\d{2}$/;
    if (!dateRegex.test(active_month)) {
      return NextResponse.json(
        { error: 'Invalid date format. Use YYYY-MM-DD' },
        { status: 400 }
      );
    }

    // Forward request to Rust backend
    const response = await fetch(`${RUST_BACKEND_URL}/api/properties`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        name,
        town,
        total_rooms,
        active_month,
      }),
    });

    const responseData = await response.json();

    if (!response.ok) {
      return NextResponse.json(
        { error: responseData.error || 'Failed to create property' },
        { status: response.status }
      );
    }

    return NextResponse.json(responseData, { status: 201 });

  } catch (error) {
    console.error('Error forwarding to Rust backend:', error);
    
    // Check if the error is due to backend being unavailable
    if (error instanceof TypeError && error.message.includes('fetch')) {
      return NextResponse.json(
        { error: 'Backend service unavailable. Please try again later.' },
        { status: 503 }
      );
    }
    
    return NextResponse.json(
      { error: 'Internal server error' },
      { status: 500 }
    );
  }
}

// GET handler for listing properties
export async function GET(request: NextRequest) {
  try {
    const response = await fetch(`${RUST_BACKEND_URL}/api/properties`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    const data = await response.json();

    if (!response.ok) {
      return NextResponse.json(
        { error: data.error || 'Failed to fetch properties' },
        { status: response.status }
      );
    }

    return NextResponse.json(data);
  } catch (error) {
    console.error('Error fetching from Rust backend:', error);
    
    if (error instanceof TypeError && error.message.includes('fetch')) {
      return NextResponse.json(
        { error: 'Backend service unavailable. Please try again later.' },
        { status: 503 }
      );
    }
    
    return NextResponse.json(
      { error: 'Internal server error' },
      { status: 500 }
    );
  }
}