#include <cstdio>
#include <cstdlib>
#include <map>
#include <string>
#include <vector>

#include "resources/HpmBuilder.h"
#include "scene/RustSceneH13.h"
#include "scene/RustWd.h"

using namespace hpl;

struct cFakeBuilder : iHpmBuilder
{
	std::map<tWString, std::string> mFiles;
	std::vector<std::string> mvCalls;
	uint64_t NowMs() override { return 0; }
	void ObjectDone() override {}
	void Warn(const char*) override {}
	void Log(const char*) override {}
	int ReadFile(const tWString& asPath, std::vector<char>& avData) override
	{
		auto it = mFiles.find(asPath);
		if (it == mFiles.end()) return 0;
		avData.assign(it->second.begin(), it->second.end());
		return 1;
	}
	void DirLight(const OhplHpmDirLight&) override {}
	void EnvParticles(const OhplHpmEnvParticles&) override {}
	void PostEffects(const OhplHpmPostEffects&) override {}
	void SkyBox(const OhplHpmSkyBox&) override {}
	bool StaticObject(const OhplHpmStaticObject&) override { return true; }
	bool Plane(const OhplHpmPlane&) override { return true; }
	bool Entity(const OhplHpmEntity&, cXmlElement*) override { return true; }
	bool Area(const OhplHpmArea&, cXmlElement*) override { return true; }
	bool Decal(const OhplHpmDecal&, cXmlElement*) override { return true; }
	void ExposureArea(const OhplHpmExposureArea&) override {}
	void Terrain(const OhplHpmTerrain&) override {}
	void* CreateMesh(const char* asFile) override { mvCalls.push_back(std::string("mesh ") + asFile); return this; }
	bool SubMeshBounds(void* apMesh, int alSub, cVector3f* apMinMax) override
	{
		mvCalls.push_back("bounds " + std::to_string(alSub));
		apMinMax[0] = cVector3f(-1);
		apMinMax[1] = cVector3f(1);
		return apMesh == this && alSub == 0;
	}
	void DetailEntity(const char* asName, const char*, void*, const cMatrixf& a_mtx) override
	{
		mvCalls.push_back(std::string("detail ") + asName + " " + std::to_string((int)a_mtx.GetTranslation().x));
	}
	void FinishStep(uint32_t alStep) override { mvCalls.push_back("finish " + std::to_string(alStep)); }
};

int main()
{
	unsetenv("OPENHPL_NO_MESH_COMBINE");
	cFakeBuilder b;
	b.mFiles[L"t.hpm"] = "<HPLMap/>";
	b.mFiles[L"t.hpm_DetailMeshes"] =
		"<HPLMapTrack_DetailMeshes><DetailMeshes><Sections><Section><DetailMesh NumOfInstances=\"2\" File=\"g.dae\">"
		"<DetailMeshEntityPositions>1 2 3 4 5 6</DetailMeshEntityPositions>"
		"<DetailMeshEntityRotations>1 0 0 0 1 0 0 0</DetailMeshEntityRotations>"
		"</DetailMesh></Section></Sections></DetailMeshes></HPLMapTrack_DetailMeshes>";
	OhplWdPod world{};
	world.mpH13Reg = ohpl_h13_reg_new();
	ParseHpmMap(b, L"t.hpm", &world);
	ohpl_h13_reg_free(world.mpH13Reg);
	const std::vector<std::string> vExpected = {"mesh g.dae", "bounds 0", "bounds 1", "detail DetailMesh_0 1", "mesh g.dae",
												"detail DetailMesh_1 4", "finish 0", "finish 1", "finish 2", "finish 3", "finish 4"};
	if (b.mvCalls == vExpected) { std::printf("HpmVtTests: ok\n"); return 0; }
	for (const std::string& s : b.mvCalls) std::fprintf(stderr, "%s\n", s.c_str());
	return 1;
}
