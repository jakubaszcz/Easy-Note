import "./App.css";

function App() {

  return (
      <main className="h-screen w-screen overflow-hidden">
        <textarea
            className="h-full w-full resize-none bg-[#1e1e1e] p-4 text-[#d4d4d4] outline-none"
            placeholder="Write the yap..."
            autoFocus
        />
      </main>
  );
}

export default App;
