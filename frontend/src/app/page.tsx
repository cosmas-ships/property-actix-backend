import Image from "next/image";
import PropertyUploadForm from "./components/property_upload_form";

export default function Home() {
  return (
    <div className="flex justify-center items-center min-h-screen">
      <PropertyUploadForm />
    </div>
  );
}
